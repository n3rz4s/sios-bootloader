use core::slice;

use uefi::{system, table::cfg};

use crate::boot::x86_64::{PhysicalAddress, uefi::UefiMemoryMapSnapshot};

const RSDP_V1_SIZE: usize = 20;
const RSDP_V2_MIN_SIZE: usize = 36;
const RSDP_MAX_SIZE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AcpiRsdpInfo {
    address: PhysicalAddress,
    length: u64,
}

impl AcpiRsdpInfo {
    pub const fn address(self) -> PhysicalAddress {
        self.address
    }

    pub const fn length(self) -> u64 {
        self.length
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AcpiRsdpError {
    NullAddress,
    NotMapped,
    InvalidSignature,
    InvalidChecksum,
    InvalidLength,
}

fn checksum_is_valid(bytes: &[u8]) -> bool {
    bytes.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte)) == 0
}

unsafe fn __sios_uefi_validate_acpi_rsdp(
    address: u64,
    memory_map: &UefiMemoryMapSnapshot,
) -> Result<AcpiRsdpInfo, AcpiRsdpError> {
    if address == 0 {
        return Err(AcpiRsdpError::NullAddress);
    }

    if !memory_map.covers_range(address, RSDP_V1_SIZE as u64) {
        return Err(AcpiRsdpError::NotMapped);
    }

    let v1 = unsafe { slice::from_raw_parts(address as *const u8, RSDP_V1_SIZE) };

    if &v1[..8] != b"RSD PTR " {
        return Err(AcpiRsdpError::InvalidSignature);
    }

    if !checksum_is_valid(v1) {
        return Err(AcpiRsdpError::InvalidChecksum);
    }

    let revision = v1[15];

    if revision < 2 {
        return Ok(AcpiRsdpInfo {
            address: PhysicalAddress::new(address),
            length: RSDP_V1_SIZE as u64,
        });
    }

    if !memory_map.covers_range(address, RSDP_V2_MIN_SIZE as u64) {
        return Err(AcpiRsdpError::NotMapped);
    }

    let v2_header = unsafe { slice::from_raw_parts(address as *const u8, RSDP_V2_MIN_SIZE) };

    let length =
        u32::from_le_bytes([v2_header[20], v2_header[21], v2_header[22], v2_header[23]]) as usize;

    if !(RSDP_V2_MIN_SIZE..=RSDP_MAX_SIZE).contains(&length) {
        return Err(AcpiRsdpError::InvalidLength);
    }

    if !memory_map.covers_range(address, length as u64) {
        return Err(AcpiRsdpError::NotMapped);
    }

    let full = unsafe { slice::from_raw_parts(address as *const u8, length) };

    if !checksum_is_valid(full) {
        return Err(AcpiRsdpError::InvalidChecksum);
    }

    Ok(AcpiRsdpInfo {
        address: PhysicalAddress::new(address),
        length: length as u64,
    })
}

pub(crate) fn __sios_uefi_find_acpi_rsdp(
    memory_map: &UefiMemoryMapSnapshot,
) -> Result<Option<AcpiRsdpInfo>, AcpiRsdpError> {
    let (acpi2, acpi1) = system::with_config_table(|entries| {
        let acpi2 = entries
            .iter()
            .find(|entry| entry.guid == cfg::ACPI2_GUID)
            .map(|entry| entry.address as u64);

        let acpi1 = entries
            .iter()
            .find(|entry| entry.guid == cfg::ACPI_GUID)
            .map(|entry| entry.address as u64);

        (acpi2, acpi1)
    });

    let mut last_error = None;

    for address in [acpi2, acpi1].into_iter().flatten() {
        match unsafe { __sios_uefi_validate_acpi_rsdp(address, memory_map) } {
            Ok(info) => return Ok(Some(info)),
            Err(error) => last_error = Some(error),
        }
    }

    match last_error {
        Some(error) => Err(error),
        None => Ok(None),
    }
}
