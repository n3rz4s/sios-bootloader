use alloc::vec::Vec;

use crate::boot::x86_64::uefi::{UefiMemoryMapSnapshot, UefiMemoryRegion, UefiMemoryType};

use super::{boot_params::E820Entry, protocol::E820MemoryType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum E820MapError {
    EmptyMemoryMap,
    InvalidEntry,
    AddressOverflow,
    OverlappingRegions,
    CapacityExceeded,
    OutOfMemory,
}

#[derive(Debug)]
pub struct E820Map {
    entries: Vec<E820Entry>,
}

impl E820Map {
    pub fn with_capacity(capacity: usize) -> Result<Self, E820MapError> {
        let mut entries = Vec::new();

        entries
            .try_reserve_exact(capacity)
            .map_err(|_| E820MapError::OutOfMemory)?;

        Ok(Self { entries })
    }

    pub fn build_from_uefi_map(
        &mut self,
        memory_map: &UefiMemoryMapSnapshot,
        soft_reserve_enabled: bool,
    ) -> Result<(), E820MapError> {
        self.entries.clear();

        let result = (|| {
            if memory_map.is_empty() {
                return Err(E820MapError::EmptyMemoryMap);
            }

            for region in memory_map.regions() {
                if self.entries.len() == self.entries.capacity() {
                    return Err(E820MapError::CapacityExceeded);
                }

                let entry = E820Entry::new(
                    region.physical_start(),
                    region.length(),
                    e820_memory_type(region, soft_reserve_enabled),
                )
                .map_err(|_| E820MapError::InvalidEntry)?;

                self.entries.push(entry);
            }

            self.normalize()
        })();

        if result.is_err() {
            self.entries.clear();
        }

        result
    }

    pub fn from_entries(entries: &[E820Entry]) -> Result<Self, E820MapError> {
        if entries.is_empty() {
            return Err(E820MapError::EmptyMemoryMap);
        }

        let mut map = Self::with_capacity(entries.len())?;

        map.entries.extend_from_slice(entries);
        map.normalize()?;

        Ok(map)
    }

    fn normalize(&mut self) -> Result<(), E820MapError> {
        if self.entries.is_empty() {
            return Err(E820MapError::EmptyMemoryMap);
        }

        self.entries.sort_unstable_by_key(|entry| entry.base());

        let original_len = self.entries.len();
        let mut write_index = 0usize;

        for read_index in 0..original_len {
            let current = self.entries[read_index];

            let current_end = current
                .base()
                .checked_add(current.length())
                .ok_or(E820MapError::AddressOverflow)?;

            if write_index != 0 {
                let previous_index = write_index - 1;
                let previous = self.entries[previous_index];

                let previous_end = previous
                    .base()
                    .checked_add(previous.length())
                    .ok_or(E820MapError::AddressOverflow)?;

                if current.base() < previous_end {
                    return Err(E820MapError::OverlappingRegions);
                }

                if current.base() == previous_end && current.memory_type() == previous.memory_type()
                {
                    let merged_length = current_end
                        .checked_sub(previous.base())
                        .ok_or(E820MapError::AddressOverflow)?;

                    self.entries[previous_index] =
                        E820Entry::new(previous.base(), merged_length, previous.memory_type())
                            .map_err(|_| E820MapError::InvalidEntry)?;

                    continue;
                }
            }

            self.entries[write_index] = current;
            write_index += 1;
        }

        self.entries.truncate(write_index);

        Ok(())
    }

    pub fn entries(&self) -> &[E820Entry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn e820_memory_type(region: &UefiMemoryRegion, soft_reserve_enabled: bool) -> E820MemoryType {
    match region.memory_type() {
        UefiMemoryType::LoaderCode
        | UefiMemoryType::LoaderData
        | UefiMemoryType::BootServicesCode
        | UefiMemoryType::BootServicesData
        | UefiMemoryType::Conventional => {
            if soft_reserve_enabled && region.is_special_purpose() {
                E820MemoryType::SoftReserved
            } else if region.is_write_back() {
                E820MemoryType::Ram
            } else {
                E820MemoryType::Reserved
            }
        }

        UefiMemoryType::AcpiReclaimable => E820MemoryType::AcpiReclaimable,

        UefiMemoryType::AcpiNvs => E820MemoryType::AcpiNvs,

        UefiMemoryType::Unusable => E820MemoryType::Unusable,

        UefiMemoryType::PersistentMemory => E820MemoryType::PersistentMemory,

        UefiMemoryType::Reserved
        | UefiMemoryType::RuntimeServicesCode
        | UefiMemoryType::RuntimeServicesData
        | UefiMemoryType::Mmio
        | UefiMemoryType::MmioPortSpace
        | UefiMemoryType::PalCode
        | UefiMemoryType::Unaccepted
        | UefiMemoryType::Other(_) => E820MemoryType::Reserved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use uefi::mem::memory_map::{MemoryAttribute, MemoryDescriptor, MemoryType};

    #[test]
    fn normalization_sorts_and_merges_adjacent_entries_of_the_same_type() {
        let entries = [
            E820Entry::new(0x8000, 0x1000, E820MemoryType::Reserved).unwrap(),
            E820Entry::new(0x4000, 0x2000, E820MemoryType::Ram).unwrap(),
            E820Entry::new(0x1000, 0x3000, E820MemoryType::Ram).unwrap(),
        ];

        let map = E820Map::from_entries(&entries).unwrap();

        assert_eq!(map.len(), 2);

        assert_eq!(map.entries()[0].base(), 0x1000);
        assert_eq!(map.entries()[0].length(), 0x5000);
        assert_eq!(map.entries()[0].memory_type(), E820MemoryType::Ram,);

        assert_eq!(map.entries()[1].base(), 0x8000);
        assert_eq!(map.entries()[1].memory_type(), E820MemoryType::Reserved,);
    }

    #[test]
    fn invalid_entry_sets_are_rejected() {
        let overlapping = [
            E820Entry::new(0x1000, 0x5000, E820MemoryType::Ram).unwrap(),
            E820Entry::new(0x4000, 0x3000, E820MemoryType::Reserved).unwrap(),
        ];

        assert_eq!(
            E820Map::from_entries(&overlapping).unwrap_err(),
            E820MapError::OverlappingRegions,
        );

        assert_eq!(
            E820Map::from_entries(&[]).unwrap_err(),
            E820MapError::EmptyMemoryMap,
        );
    }

    #[test]
    fn uefi_memory_types_are_translated_to_linux_e820_types() {
        let descriptors = [
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0x1000,
                virt_start: 0,
                page_count: 2,
                att: MemoryAttribute::from_bits_truncate(0x8),
            },
            MemoryDescriptor {
                ty: MemoryType(2),
                phys_start: 0x3000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::from_bits_truncate(0x8),
            },
            MemoryDescriptor {
                ty: MemoryType(9),
                phys_start: 0x4000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::empty(),
            },
            MemoryDescriptor {
                ty: MemoryType(10),
                phys_start: 0x5000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::empty(),
            },
            MemoryDescriptor {
                ty: MemoryType(8),
                phys_start: 0x6000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::empty(),
            },
            MemoryDescriptor {
                ty: MemoryType(14),
                phys_start: 0x7000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::empty(),
            },
            MemoryDescriptor {
                ty: MemoryType(5),
                phys_start: 0x8000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::from_bits_truncate(0x8),
            },
            MemoryDescriptor {
                ty: MemoryType(0x8000_0001),
                phys_start: 0x9000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::from_bits_truncate(0x8),
            },
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0xA000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::empty(),
            },
        ];

        let mut snapshot = UefiMemoryMapSnapshot::with_capacity(descriptors.len()).unwrap();

        snapshot.capture(descriptors.iter()).unwrap();

        let mut map = E820Map::with_capacity(descriptors.len()).unwrap();

        map.build_from_uefi_map(&snapshot, true).unwrap();

        assert_eq!(map.len(), 6);

        assert_eq!(map.entries()[0].base(), 0x1000);
        assert_eq!(map.entries()[0].length(), 0x3000);
        assert_eq!(map.entries()[0].memory_type(), E820MemoryType::Ram,);

        assert_eq!(
            map.entries()[1].memory_type(),
            E820MemoryType::AcpiReclaimable,
        );

        assert_eq!(map.entries()[2].memory_type(), E820MemoryType::AcpiNvs,);

        assert_eq!(map.entries()[3].memory_type(), E820MemoryType::Unusable,);

        assert_eq!(
            map.entries()[4].memory_type(),
            E820MemoryType::PersistentMemory,
        );

        assert_eq!(map.entries()[5].base(), 0x8000);
        assert_eq!(map.entries()[5].length(), 0x3000);
        assert_eq!(map.entries()[5].memory_type(), E820MemoryType::Reserved,);
    }

    #[test]
    fn soft_reserved_attribute_can_be_disabled_by_kernel_command_line_policy() {
        let descriptor = MemoryDescriptor {
            ty: MemoryType(7),
            phys_start: 0x1000,
            virt_start: 0,
            page_count: 1,
            att: MemoryAttribute::from_bits_truncate(0x0004_0008),
        };

        let mut snapshot = UefiMemoryMapSnapshot::with_capacity(1).unwrap();

        snapshot.capture([&descriptor]).unwrap();

        let mut map = E820Map::with_capacity(1).unwrap();

        map.build_from_uefi_map(&snapshot, true).unwrap();

        assert_eq!(map.entries()[0].memory_type(), E820MemoryType::SoftReserved,);

        map.build_from_uefi_map(&snapshot, false).unwrap();

        assert_eq!(map.entries()[0].memory_type(), E820MemoryType::Ram,);
    }
}
