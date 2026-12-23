use alloc::vec::Vec;

use uefi::{boot, mem::memory_map::MemoryMap};

use crate::boot::{
    MemoryRegion, PhysicalAddress, PhysicalPageAllocator, UefiMemoryMapSnapshot, UefiPageBuffer,
};

use crate::runtime::error::{RuntimeContext, RuntimeError, RuntimeResult};

use super::{MAP_CAPACITY, MAX_PHYSICAL_ALLOCATIONS};

pub(super) struct BootMemory {
    pub map: UefiMemoryMapSnapshot,

    pub allocator: PhysicalPageAllocator,
}

impl BootMemory {
    pub fn __sios_uefi_capture() -> RuntimeResult<Self> {
        let mut regions = Vec::<MemoryRegion>::new();

        regions
            .try_reserve_exact(MAP_CAPACITY)
            .map_err(|_| RuntimeError::allocation("Cannot reserve physical regions"))?;

        let mut map = UefiMemoryMapSnapshot::with_capacity(MAP_CAPACITY)
            .context("Cannot reserve UEFI snapshot")?;

        let mut allocator =
            PhysicalPageAllocator::with_capacity(MAP_CAPACITY, MAX_PHYSICAL_ALLOCATIONS)
                .context("Cannot initialize physical allocator")?;

        let firmware = boot::memory_map(boot::MemoryType::LOADER_DATA)
            .map_err(|error| RuntimeError::new("Cannot acquire UEFI memory map", error.status()))?;

        if firmware.len() > MAP_CAPACITY {
            return Err(RuntimeError::allocation(
                "UEFI descriptor capacity exceeded",
            ));
        }

        map.capture(firmware.entries())
            .context("Invalid UEFI memory map")?;

        drop(firmware);

        map.write_allocator_regions(&mut regions)
            .context("Cannot construct physical regions")?;

        allocator
            .initialize_from_regions(&mut regions)
            .context("Physical allocator rejected regions")?;

        Ok(Self { map, allocator })
    }

    pub fn __sios_uefi_allocate(
        &mut self,
        pages: u64,
        maximum: Option<PhysicalAddress>,
    ) -> RuntimeResult<UefiPageBuffer> {
        UefiPageBuffer::__sios_uefi_allocate_from_allocator(&mut self.allocator, pages, maximum)
            .context("UEFI page allocation failed")
    }
}
