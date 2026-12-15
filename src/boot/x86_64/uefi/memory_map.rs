use alloc::vec::Vec;

use uefi::mem::memory_map::MemoryDescriptor;

use crate::boot::x86_64::{
    PhysicalAddress,
    memory::{MemoryRegion, MemoryRegionKind, PAGE_SIZE},
};

const EFI_MEMORY_WB: u64 = 0x0000_0000_0000_0008;
const EFI_MEMORY_SP: u64 = 0x0000_0000_0004_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UefiMemoryType {
    Reserved,

    LoaderCode,
    LoaderData,

    BootServicesCode,
    BootServicesData,

    RuntimeServicesCode,
    RuntimeServicesData,

    Conventional,

    Unusable,

    AcpiReclaimable,
    AcpiNvs,

    Mmio,
    MmioPortSpace,

    PalCode,

    PersistentMemory,

    Unaccepted,

    Other(u32),
}

impl UefiMemoryType {
    const fn from_raw(raw_type: u32) -> Self {
        match raw_type {
            0 => Self::Reserved,
            1 => Self::LoaderCode,
            2 => Self::LoaderData,
            3 => Self::BootServicesCode,
            4 => Self::BootServicesData,
            5 => Self::RuntimeServicesCode,
            6 => Self::RuntimeServicesData,
            7 => Self::Conventional,
            8 => Self::Unusable,
            9 => Self::AcpiReclaimable,
            10 => Self::AcpiNvs,
            11 => Self::Mmio,
            12 => Self::MmioPortSpace,
            13 => Self::PalCode,
            14 => Self::PersistentMemory,
            15 => Self::Unaccepted,
            other => Self::Other(other),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UefiMemoryRegion {
    physical_start: u64,
    length: u64,

    raw_memory_type: u32,
    memory_type: UefiMemoryType,

    attributes: u64,
}

impl UefiMemoryRegion {
    pub const fn physical_start(&self) -> u64 {
        self.physical_start
    }

    pub const fn length(&self) -> u64 {
        self.length
    }

    pub const fn end_exclusive(&self) -> u64 {
        self.physical_start + self.length
    }

    pub const fn raw_memory_type(&self) -> u32 {
        self.raw_memory_type
    }

    pub const fn memory_type(&self) -> UefiMemoryType {
        self.memory_type
    }

    pub const fn attributes(&self) -> u64 {
        self.attributes
    }

    pub const fn is_write_back(&self) -> bool {
        self.attributes & EFI_MEMORY_WB != 0
    }

    pub const fn is_special_purpose(&self) -> bool {
        self.attributes & EFI_MEMORY_SP != 0
    }

    fn allocator_kind(&self) -> MemoryRegionKind {
        match self.memory_type {
            UefiMemoryType::Conventional => {
                if self.is_write_back() && !self.is_special_purpose() {
                    MemoryRegionKind::Usable
                } else {
                    MemoryRegionKind::Reserved
                }
            }

            UefiMemoryType::AcpiReclaimable => MemoryRegionKind::AcpiReclaimable,

            UefiMemoryType::AcpiNvs => MemoryRegionKind::AcpiNvs,

            UefiMemoryType::Unusable => MemoryRegionKind::Unusable,

            UefiMemoryType::PersistentMemory => MemoryRegionKind::Persistent,

            UefiMemoryType::Mmio | UefiMemoryType::MmioPortSpace | UefiMemoryType::PalCode => {
                MemoryRegionKind::Mmio
            }

            UefiMemoryType::Other(_) => MemoryRegionKind::Unknown,

            UefiMemoryType::Reserved | UefiMemoryType::Unaccepted => MemoryRegionKind::Reserved,

            UefiMemoryType::LoaderCode
            | UefiMemoryType::LoaderData
            | UefiMemoryType::BootServicesCode
            | UefiMemoryType::BootServicesData
            | UefiMemoryType::RuntimeServicesCode
            | UefiMemoryType::RuntimeServicesData => MemoryRegionKind::Firmware,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UefiMemoryMapError {
    EmptyMemoryMap,

    TooManyDescriptors,

    InvalidDescriptor,

    AddressOverflow,

    OverlappingDescriptors,

    OutOfMemory,

    OutputCapacityExceeded,
}

#[derive(Debug)]
pub struct UefiMemoryMapSnapshot {
    regions: Vec<UefiMemoryRegion>,
}

impl UefiMemoryMapSnapshot {
    pub fn with_capacity(capacity: usize) -> Result<Self, UefiMemoryMapError> {
        let mut regions = Vec::new();

        regions
            .try_reserve_exact(capacity)
            .map_err(|_| UefiMemoryMapError::OutOfMemory)?;

        Ok(Self { regions })
    }

    pub fn capture<'a, I>(&mut self, descriptors: I) -> Result<(), UefiMemoryMapError>
    where
        I: IntoIterator<Item = &'a MemoryDescriptor>,
    {
        self.regions.clear();

        let result = (|| {
            for descriptor in descriptors {
                if descriptor.page_count == 0 {
                    return Err(UefiMemoryMapError::InvalidDescriptor);
                }

                if descriptor.phys_start % PAGE_SIZE != 0 {
                    return Err(UefiMemoryMapError::InvalidDescriptor);
                }

                let length = descriptor
                    .page_count
                    .checked_mul(PAGE_SIZE)
                    .ok_or(UefiMemoryMapError::AddressOverflow)?;

                descriptor
                    .phys_start
                    .checked_add(length)
                    .ok_or(UefiMemoryMapError::AddressOverflow)?;

                if self.regions.len() == self.regions.capacity() {
                    return Err(UefiMemoryMapError::TooManyDescriptors);
                }

                let raw_memory_type = descriptor.ty.0;

                self.regions.push(UefiMemoryRegion {
                    physical_start: descriptor.phys_start,
                    length,

                    raw_memory_type,
                    memory_type: UefiMemoryType::from_raw(raw_memory_type),

                    attributes: descriptor.att.bits(),
                });
            }

            if self.regions.is_empty() {
                return Err(UefiMemoryMapError::EmptyMemoryMap);
            }

            self.regions
                .sort_unstable_by_key(|region| region.physical_start);

            for pair in self.regions.windows(2) {
                if pair[1].physical_start < pair[0].end_exclusive() {
                    return Err(UefiMemoryMapError::OverlappingDescriptors);
                }
            }

            Ok(())
        })();

        if result.is_err() {
            self.regions.clear();
        }

        result
    }

    pub fn write_allocator_regions(
        &self,
        output: &mut Vec<MemoryRegion>,
    ) -> Result<(), UefiMemoryMapError> {
        output.clear();

        if output.capacity() < self.regions.len() {
            return Err(UefiMemoryMapError::OutputCapacityExceeded);
        }

        for region in &self.regions {
            let allocator_region = match MemoryRegion::new(
                PhysicalAddress::new(region.physical_start),
                region.length,
                region.allocator_kind(),
            ) {
                Ok(allocator_region) => allocator_region,
                Err(_) => {
                    output.clear();
                    return Err(UefiMemoryMapError::InvalidDescriptor);
                }
            };

            output.push(allocator_region);
        }

        Ok(())
    }

    pub fn covers_range(&self, start: u64, length: u64) -> bool {
        if length == 0 {
            return false;
        }

        let Some(end) = start.checked_add(length) else {
            return false;
        };

        let mut cursor = start;

        for region in &self.regions {
            if region.end_exclusive() <= cursor {
                continue;
            }

            if region.physical_start() > cursor {
                return false;
            }

            cursor = region.end_exclusive().min(end);

            if cursor == end {
                return true;
            }
        }

        false
    }

    pub fn regions(&self) -> &[UefiMemoryRegion] {
        &self.regions
    }

    pub fn len(&self) -> usize {
        self.regions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use uefi::mem::memory_map::{MemoryAttribute, MemoryDescriptor, MemoryType};

    #[test]
    fn allocator_projection_only_exposes_conventional_write_back_memory() {
        let descriptors = [
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0x1000,
                virt_start: 0,
                page_count: 2,
                att: MemoryAttribute::from_bits_truncate(EFI_MEMORY_WB),
            },
            MemoryDescriptor {
                ty: MemoryType(4),
                phys_start: 0x3000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::from_bits_truncate(EFI_MEMORY_WB),
            },
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0x4000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::from_bits_truncate(EFI_MEMORY_WB | EFI_MEMORY_SP),
            },
        ];

        let mut snapshot = UefiMemoryMapSnapshot::with_capacity(descriptors.len()).unwrap();

        snapshot.capture(descriptors.iter()).unwrap();

        let mut allocator_regions = Vec::new();

        allocator_regions
            .try_reserve_exact(descriptors.len())
            .unwrap();

        snapshot
            .write_allocator_regions(&mut allocator_regions)
            .unwrap();

        assert_eq!(allocator_regions[0].kind(), MemoryRegionKind::Usable,);

        assert_eq!(allocator_regions[1].kind(), MemoryRegionKind::Firmware,);

        assert_eq!(allocator_regions[2].kind(), MemoryRegionKind::Reserved,);
    }

    #[test]
    fn overlapping_uefi_descriptors_are_rejected() {
        let descriptors = [
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0x1000,
                virt_start: 0,
                page_count: 3,
                att: MemoryAttribute::from_bits_truncate(EFI_MEMORY_WB),
            },
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0x3000,
                virt_start: 0,
                page_count: 1,
                att: MemoryAttribute::from_bits_truncate(EFI_MEMORY_WB),
            },
        ];

        let mut snapshot = UefiMemoryMapSnapshot::with_capacity(descriptors.len()).unwrap();

        assert_eq!(
            snapshot.capture(descriptors.iter()),
            Err(UefiMemoryMapError::OverlappingDescriptors),
        );

        assert!(snapshot.is_empty());
    }

    #[test]
    fn covers_range_accepts_range_spanning_adjacent_descriptors() {
        let descriptors = [
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0x1000,
                virt_start: 0,
                page_count: 2,
                att: MemoryAttribute::from_bits_truncate(EFI_MEMORY_WB),
            },
            MemoryDescriptor {
                ty: MemoryType(7),
                phys_start: 0x3000,
                virt_start: 0,
                page_count: 2,
                att: MemoryAttribute::from_bits_truncate(EFI_MEMORY_WB),
            },
        ];

        let mut map = UefiMemoryMapSnapshot::with_capacity(2).unwrap();
        map.capture(descriptors.iter()).unwrap();

        assert!(map.covers_range(0x1000, 0x4000));
        assert!(map.covers_range(0x2000, 0x1000));
        assert!(!map.covers_range(0x1000, 0x5000));
        assert!(!map.covers_range(u64::MAX - 0xFFF, 0x2000));
    }
}
