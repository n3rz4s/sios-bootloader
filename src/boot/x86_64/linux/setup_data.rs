use super::{
    boot_params::E820Entry,
    protocol::{E820_ENTRY_SIZE, SETUP_DATA_HEADER_SIZE, SETUP_E820_EXT},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetupDataError {
    EmptyEntries,
    InvalidEntry,
    LengthOverflow,
    BufferTooSmall,
}

pub(crate) fn __sios_linux_write_e820_extension(
    buffer: &mut [u8],
    entries: &[E820Entry],
) -> Result<usize, SetupDataError> {
    if entries.is_empty() {
        return Err(SetupDataError::EmptyEntries);
    }

    let payload_size = entries
        .len()
        .checked_mul(E820_ENTRY_SIZE)
        .ok_or(SetupDataError::LengthOverflow)?;

    let payload_size_u32 =
        u32::try_from(payload_size).map_err(|_| SetupDataError::LengthOverflow)?;

    let total_size = SETUP_DATA_HEADER_SIZE
        .checked_add(payload_size)
        .ok_or(SetupDataError::LengthOverflow)?;

    let node = buffer
        .get_mut(..total_size)
        .ok_or(SetupDataError::BufferTooSmall)?;

    let mut previous_end = None;

    for entry in entries {
        let end = entry
            .base()
            .checked_add(entry.length())
            .ok_or(SetupDataError::InvalidEntry)?;

        if entry.length() == 0 {
            return Err(SetupDataError::InvalidEntry);
        }

        if let Some(previous) = previous_end {
            if entry.base() < previous {
                return Err(SetupDataError::InvalidEntry);
            }
        }

        previous_end = Some(end);
    }

    node.fill(0);

    node[0..8].copy_from_slice(&0u64.to_le_bytes());

    node[8..12].copy_from_slice(&SETUP_E820_EXT.to_le_bytes());

    node[12..16].copy_from_slice(&payload_size_u32.to_le_bytes());

    for (index, entry) in entries.iter().enumerate() {
        let offset = SETUP_DATA_HEADER_SIZE + index * E820_ENTRY_SIZE;

        node[offset..offset + 8].copy_from_slice(&entry.base().to_le_bytes());

        node[offset + 8..offset + 16].copy_from_slice(&entry.length().to_le_bytes());

        node[offset + 16..offset + 20].copy_from_slice(&(entry.memory_type() as u32).to_le_bytes());
    }

    Ok(total_size)
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;
    use crate::boot::x86_64::linux::protocol::E820MemoryType;

    #[test]
    fn e820_extension_writes_correct_header_and_entries() {
        let entries = [
            E820Entry::new(0x100000, 0x200000, E820MemoryType::Ram).unwrap(),
            E820Entry::new(0x400000, 0x100000, E820MemoryType::Reserved).unwrap(),
        ];

        let mut buffer = vec![0u8; 4096];

        let written = __sios_linux_write_e820_extension(&mut buffer, &entries).unwrap();

        assert_eq!(written, 16 + 2 * 20);

        assert_eq!(
            u32::from_le_bytes(buffer[8..12].try_into().unwrap()),
            SETUP_E820_EXT,
        );

        assert_eq!(u32::from_le_bytes(buffer[12..16].try_into().unwrap()), 40,);

        assert_eq!(
            u64::from_le_bytes(buffer[16..24].try_into().unwrap()),
            0x100000,
        );

        assert_eq!(
            u64::from_le_bytes(buffer[24..32].try_into().unwrap()),
            0x200000,
        );

        assert_eq!(
            u32::from_le_bytes(buffer[32..36].try_into().unwrap()),
            E820MemoryType::Ram as u32,
        );
    }

    #[test]
    fn e820_extension_rejects_small_buffer() {
        let entries = [E820Entry::new(0x100000, 0x1000, E820MemoryType::Ram).unwrap()];

        let mut buffer = [0u8; 16];

        assert_eq!(
            __sios_linux_write_e820_extension(&mut buffer, &entries,),
            Err(SetupDataError::BufferTooSmall),
        );
    }
}
