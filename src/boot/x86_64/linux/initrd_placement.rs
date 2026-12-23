use super::header::SetupHeader;

use crate::boot::x86_64::{
    PhysicalAddress,
    memory::{
        AllocationRequest, AllocationStrategy, MemoryError, PAGE_SIZE, PageAllocation,
        PhysicalPageAllocator,
    },
};

const MIN_INITRD_ADDRESS: u64 = 0x10_0000;

const FOUR_GIB: u64 = 1u64 << 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitrdPlacementError {
    EmptyImage,

    UnsupportedProtocol,

    MissingAddressMaximum,
    InvalidAddressMaximum,

    ImageTooLarge,

    AddressOverflow,

    NoSuitableMemory,

    Memory(MemoryError),

    SourceSizeMismatch,

    DestinationBufferTooSmall,
}

#[must_use]
#[derive(Debug)]
pub struct InitrdPlacement {
    allocation: PageAllocation,
    address: PhysicalAddress,
    image_size: usize,
}

impl InitrdPlacement {
    pub fn allocate(
        image: &[u8],
        header: &SetupHeader,
        allocator: &mut PhysicalPageAllocator,
    ) -> Result<Self, InitrdPlacementError> {
        if image.is_empty() {
            return Err(InitrdPlacementError::EmptyImage);
        }

        if !header.protocol_version().supports_native_x86_64_protocol() {
            return Err(InitrdPlacementError::UnsupportedProtocol);
        }

        let maximum = header
            .initrd_addr_max()
            .ok_or(InitrdPlacementError::MissingAddressMaximum)?;

        if maximum == 0 {
            return Err(InitrdPlacementError::InvalidAddressMaximum);
        }

        let image_size =
            u64::try_from(image.len()).map_err(|_| InitrdPlacementError::ImageTooLarge)?;

        let page_count = image_size
            .checked_add(PAGE_SIZE - 1)
            .ok_or(InitrdPlacementError::AddressOverflow)?
            / PAGE_SIZE;

        let allocation_size = page_count
            .checked_mul(PAGE_SIZE)
            .ok_or(InitrdPlacementError::AddressOverflow)?;

        let allocation = if header.supports_above_4g() {
            let request = AllocationRequest::new(page_count)
                .with_min_address(PhysicalAddress::new(FOUR_GIB))
                .with_alignment(PAGE_SIZE)
                .with_strategy(AllocationStrategy::HighestAddress);

            try_allocate(allocator, request)?
        } else {
            None
        };

        let allocation = match allocation {
            Some(allocation) => allocation,
            None => Self::allocate_below_maximum(
                allocator,
                page_count,
                allocation_size,
                image_size,
                maximum,
            )?,
        };

        let address = allocation.base_address();

        let content_end = address
            .as_u64()
            .checked_add(image_size)
            .ok_or(InitrdPlacementError::AddressOverflow)?;

        if !header.supports_above_4g() && content_end > u64::from(maximum) + 1 {
            let _ = allocator.free(allocation);
            return Err(InitrdPlacementError::InvalidAddressMaximum);
        }

        Ok(Self {
            allocation,
            address,
            image_size: image.len(),
        })
    }

    fn allocate_below_maximum(
        allocator: &mut PhysicalPageAllocator,
        page_count: u64,
        allocation_size: u64,
        image_size: u64,
        maximum: u32,
    ) -> Result<PageAllocation, InitrdPlacementError> {
        let maximum_end_exclusive = u64::from(maximum)
            .checked_add(1)
            .ok_or(InitrdPlacementError::AddressOverflow)?;

        let highest_legal_start = maximum_end_exclusive
            .checked_sub(image_size)
            .ok_or(InitrdPlacementError::NoSuitableMemory)?;

        let highest_legal_start = highest_legal_start & !(PAGE_SIZE - 1);

        if highest_legal_start < MIN_INITRD_ADDRESS {
            return Err(InitrdPlacementError::NoSuitableMemory);
        }

        let maximum_allocation_end = highest_legal_start
            .checked_add(allocation_size)
            .ok_or(InitrdPlacementError::AddressOverflow)?;

        let request = AllocationRequest::new(page_count)
            .with_min_address(PhysicalAddress::new(MIN_INITRD_ADDRESS))
            .with_max_address_exclusive(PhysicalAddress::new(maximum_allocation_end))
            .with_alignment(PAGE_SIZE)
            .with_strategy(AllocationStrategy::HighestAddress);

        try_allocate(allocator, request)?.ok_or(InitrdPlacementError::NoSuitableMemory)
    }

    pub const fn address(&self) -> PhysicalAddress {
        self.address
    }

    pub const fn image_size(&self) -> usize {
        self.image_size
    }

    pub const fn page_count(&self) -> u64 {
        self.allocation.page_count()
    }

    pub const fn allocation_size(&self) -> u64 {
        self.allocation.size_bytes()
    }

    pub fn end_exclusive(&self) -> PhysicalAddress {
        self.allocation.end_exclusive()
    }

    pub fn copy_into(
        &self,
        image: &[u8],
        destination: &mut [u8],
    ) -> Result<(), InitrdPlacementError> {
        if image.len() != self.image_size {
            return Err(InitrdPlacementError::SourceSizeMismatch);
        }

        let allocation_size = usize::try_from(self.allocation.size_bytes())
            .map_err(|_| InitrdPlacementError::ImageTooLarge)?;

        if destination.len() < allocation_size {
            return Err(InitrdPlacementError::DestinationBufferTooSmall);
        }

        destination[..allocation_size].fill(0);
        destination[..self.image_size].copy_from_slice(image);

        Ok(())
    }

    pub fn release(self, allocator: &mut PhysicalPageAllocator) -> Result<(), MemoryError> {
        allocator.free(self.allocation)
    }
}

fn try_allocate(
    allocator: &mut PhysicalPageAllocator,
    request: AllocationRequest,
) -> Result<Option<PageAllocation>, InitrdPlacementError> {
    match allocator.allocate(request) {
        Ok(allocation) => Ok(Some(allocation)),
        Err(MemoryError::NoSuitableMemory) => Ok(None),
        Err(error) => Err(InitrdPlacementError::Memory(error)),
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    use crate::boot::x86_64::linux::SetupHeader;
    use crate::boot::x86_64::memory::{MemoryRegion, MemoryRegionKind};

    fn put_u16(image: &mut [u8], offset: usize, value: u16) {
        image[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn put_u32(image: &mut [u8], offset: usize, value: u32) {
        image[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn put_u64(image: &mut [u8], offset: usize, value: u64) {
        image[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn make_header(supports_above_4g: bool) -> SetupHeader {
        let mut image = vec![0u8; 4096];

        image[0x1F1] = 1;

        put_u32(&mut image, 0x1F4, 64);
        put_u16(&mut image, 0x1FE, 0xAA55);

        image[0x200] = 0xEB;
        image[0x201] = 0x6A;
        image[0x202..0x206].copy_from_slice(b"HdrS");

        put_u16(&mut image, 0x206, 0x020F);

        image[0x211] = 1;

        put_u32(&mut image, 0x22C, 0x37FF_FFFF);
        put_u32(&mut image, 0x230, 0x20_0000);

        image[0x234] = 1;
        image[0x235] = 12;

        let xloadflags = if supports_above_4g { 0x0003 } else { 0x0001 };

        put_u16(&mut image, 0x236, xloadflags);

        put_u32(&mut image, 0x238, 2047);
        put_u64(&mut image, 0x258, 0x20_0000);
        put_u32(&mut image, 0x260, 0x40_0000);

        SetupHeader::parse(&image).unwrap()
    }

    fn usable(start: u64, length: u64) -> MemoryRegion {
        MemoryRegion::new(
            PhysicalAddress::new(start),
            length,
            MemoryRegionKind::Usable,
        )
        .unwrap()
    }

    #[test]
    fn placement_prefers_high_memory_and_respects_low_limit() {
        let source = vec![0x5A; 5001];

        let high_header = make_header(true);

        let high_regions = [usable(0x10_0000, 0x10_0000), usable(FOUR_GIB, 0x10_0000)];

        let mut high_allocator = PhysicalPageAllocator::new(&high_regions).unwrap();

        let high = InitrdPlacement::allocate(&source, &high_header, &mut high_allocator).unwrap();

        assert!(high.address().as_u64() >= FOUR_GIB);

        assert_eq!(high.page_count(), 2);

        let low_header = make_header(false);

        let low_regions = [usable(0x10_0000, 0x3_0000_0000)];

        let mut low_allocator = PhysicalPageAllocator::new(&low_regions).unwrap();

        let low = InitrdPlacement::allocate(&source, &low_header, &mut low_allocator).unwrap();

        assert!(low.address().as_u64() < FOUR_GIB);

        assert!(low.end_exclusive().as_u64() - 1 <= 0x37FF_FFFF,);
    }

    #[test]
    fn copy_preserves_initrd_and_zeroes_page_padding() {
        let source = vec![0xA5; 5001];
        let header = make_header(false);

        let regions = [usable(0x10_0000, 0x20_0000)];

        let mut allocator = PhysicalPageAllocator::new(&regions).unwrap();

        let placement = InitrdPlacement::allocate(&source, &header, &mut allocator).unwrap();

        let mut destination = vec![0xCC; placement.allocation_size() as usize];

        placement.copy_into(&source, &mut destination).unwrap();

        assert_eq!(&destination[..source.len()], source.as_slice());

        assert!(destination[source.len()..].iter().all(|byte| *byte == 0));
    }
}
