use alloc::vec::Vec;

use core::ptr::NonNull;

use uefi::boot::{self, AllocateType, MemoryType};

use crate::boot::x86_64::{
    PhysicalAddress,
    memory::{
        PAGE_SIZE,
        paging::{PageTable, PageTableStorage, PageTableStorageError},
    },
};

#[derive(Debug, Clone, Copy)]
struct UefiPageTableFrame {
    physical_address: PhysicalAddress,
    pointer: NonNull<PageTable>,
}

#[derive(Debug)]
pub struct UefiPageTableMemory {
    frames: Vec<UefiPageTableFrame>,
}

impl UefiPageTableMemory {
    pub fn with_capacity(capacity: usize) -> Result<Self, PageTableStorageError> {
        let mut frames = Vec::new();

        frames
            .try_reserve_exact(capacity)
            .map_err(|_| PageTableStorageError::OutOfMemory)?;

        Ok(Self { frames })
    }

    pub fn frame_addresses(&self) -> impl Iterator<Item = PhysicalAddress> + '_ {
        self.frames.iter().map(|frame| frame.physical_address)
    }

    pub const fn allocated_table_count(&self) -> usize {
        self.frames.len()
    }

    pub fn preserve_for_handoff(self) {
        core::mem::forget(self);
    }
}

impl PageTableStorage for UefiPageTableMemory {
    fn allocate_zeroed_table(&mut self) -> Result<PhysicalAddress, PageTableStorageError> {
        if self.frames.len() == self.frames.capacity() {
            return Err(PageTableStorageError::CapacityExceeded);
        }

        let pointer = boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, 1)
            .map_err(|_| PageTableStorageError::FirmwareFailure)?;

        let physical_address = PhysicalAddress::new(pointer.as_ptr() as u64);

        if physical_address.as_u64() % PAGE_SIZE != 0 {
            let _ = unsafe { boot::free_pages(pointer, 1) };

            return Err(PageTableStorageError::InvalidFrame);
        }

        let insertion_index = match self
            .frames
            .binary_search_by_key(&physical_address.as_u64(), |frame| {
                frame.physical_address.as_u64()
            }) {
            Ok(_) => {
                let _ = unsafe { boot::free_pages(pointer, 1) };

                return Err(PageTableStorageError::InvalidFrame);
            }

            Err(index) => index,
        };

        let table_pointer = pointer.cast::<PageTable>();

        unsafe {
            table_pointer.as_ptr().write(PageTable::zeroed());
        }

        self.frames.insert(
            insertion_index,
            UefiPageTableFrame {
                physical_address,
                pointer: table_pointer,
            },
        );

        Ok(physical_address)
    }

    fn table(&self, address: PhysicalAddress) -> Result<&PageTable, PageTableStorageError> {
        let index = self
            .frames
            .binary_search_by_key(&address.as_u64(), |frame| frame.physical_address.as_u64())
            .map_err(|_| PageTableStorageError::FrameNotFound)?;

        let frame = &self.frames[index];

        unsafe { Ok(frame.pointer.as_ref()) }
    }

    fn table_mut(
        &mut self,
        address: PhysicalAddress,
    ) -> Result<&mut PageTable, PageTableStorageError> {
        let index = self
            .frames
            .binary_search_by_key(&address.as_u64(), |frame| frame.physical_address.as_u64())
            .map_err(|_| PageTableStorageError::FrameNotFound)?;

        let frame = &mut self.frames[index];

        unsafe { Ok(frame.pointer.as_mut()) }
    }
}

impl Drop for UefiPageTableMemory {
    fn drop(&mut self) {
        for frame in &self.frames {
            let _ = unsafe { boot::free_pages(frame.pointer.cast::<u8>(), 1) };
        }
    }
}
