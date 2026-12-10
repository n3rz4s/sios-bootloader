use core::{ptr, ptr::NonNull};

use uefi::Status;
use uefi::boot::{self, AllocateType, MemoryType};

use crate::boot::x86_64::{
    PhysicalAddress,
    memory::{AllocationRequest, MemoryError, PAGE_SIZE, PhysicalPageAllocator},
};

#[derive(Debug)]
pub enum UefiPageBufferError {
    InvalidPageCount,
    SizeOverflow,
    Memory(MemoryError),
    Firmware(Status),
    AddressMismatch,
}

pub struct UefiPageBuffer {
    pointer: NonNull<u8>,
    physical_address: PhysicalAddress,
    page_count: usize,
    byte_len: usize,
}

impl UefiPageBuffer {
    pub(crate) fn __sios_uefi_allocate_at(
        address: PhysicalAddress,
        page_count: u64,
    ) -> Result<Self, UefiPageBufferError> {
        let page_count =
            usize::try_from(page_count).map_err(|_| UefiPageBufferError::InvalidPageCount)?;

        if page_count == 0 || address.as_u64() % PAGE_SIZE != 0 {
            return Err(UefiPageBufferError::InvalidPageCount);
        }

        let byte_len = page_count
            .checked_mul(PAGE_SIZE as usize)
            .ok_or(UefiPageBufferError::SizeOverflow)?;

        let pointer = boot::allocate_pages(
            AllocateType::Address(address.as_u64()),
            MemoryType::LOADER_DATA,
            page_count,
        )
        .map_err(|error| UefiPageBufferError::Firmware(error.status()))?;

        if pointer.as_ptr() as u64 != address.as_u64() {
            let _ = unsafe { boot::free_pages(pointer, page_count) };

            return Err(UefiPageBufferError::AddressMismatch);
        }

        unsafe {
            ptr::write_bytes(pointer.as_ptr(), 0, byte_len);
        }

        Ok(Self {
            pointer,
            physical_address: address,
            page_count,
            byte_len,
        })
    }

    pub(crate) fn __sios_uefi_allocate_from_allocator(
        allocator: &mut PhysicalPageAllocator,
        page_count: u64,
        max_address_exclusive: Option<PhysicalAddress>,
    ) -> Result<Self, UefiPageBufferError> {
        if page_count == 0 {
            return Err(UefiPageBufferError::InvalidPageCount);
        }

        let mut request = AllocationRequest::new(page_count);

        if let Some(maximum) = max_address_exclusive {
            request = request.with_max_address_exclusive(maximum);
        }

        let allocation = allocator
            .allocate(request)
            .map_err(UefiPageBufferError::Memory)?;

        match Self::__sios_uefi_allocate_at(allocation.base_address(), page_count) {
            Ok(buffer) => Ok(buffer),

            Err(error) => {
                let _ = allocator.free(allocation);
                Err(error)
            }
        }
    }

    pub const fn physical_address(&self) -> PhysicalAddress {
        self.physical_address
    }

    pub const fn page_count(&self) -> usize {
        self.page_count
    }

    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.pointer.as_ptr(), self.byte_len) }
    }
}

impl Drop for UefiPageBuffer {
    fn drop(&mut self) {
        let _ = unsafe { boot::free_pages(self.pointer, self.page_count) };
    }
}
