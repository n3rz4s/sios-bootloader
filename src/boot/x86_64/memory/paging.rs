use crate::boot::x86_64::PhysicalAddress;

use super::PAGE_SIZE;

pub const PAGE_TABLE_ENTRIES: usize = 512;

const PAGE_SHIFT: u32 = 12;

const INDEX_BITS: u32 = 9;

const ENTRY_PRESENT: u64 = 1 << 0;
const ENTRY_WRITABLE: u64 = 1 << 1;
const ENTRY_USER: u64 = 1 << 2;
const ENTRY_WRITE_THROUGH: u64 = 1 << 3;
const ENTRY_CACHE_DISABLE: u64 = 1 << 4;
const ENTRY_HUGE_PAGE: u64 = 1 << 7;
const ENTRY_GLOBAL: u64 = 1 << 8;
const ENTRY_NO_EXECUTE: u64 = 1 << 63;

const TABLE_ADDRESS_MASK: u64 = 0x000F_FFFF_FFFF_F000;

const LEAF_FLAGS_MASK: u64 = ENTRY_WRITABLE
    | ENTRY_USER
    | ENTRY_WRITE_THROUGH
    | ENTRY_CACHE_DISABLE
    | ENTRY_GLOBAL
    | ENTRY_NO_EXECUTE;

const INTERMEDIATE_FLAGS: u64 = ENTRY_PRESENT | ENTRY_WRITABLE | ENTRY_USER;

const MIN_PHYSICAL_ADDRESS_BITS: u8 = 32;
const MAX_PHYSICAL_ADDRESS_BITS: u8 = 52;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PagingMode {
    FourLevel,
    FiveLevel,
}

impl PagingMode {
    pub const fn level_count(self) -> u8 {
        match self {
            Self::FourLevel => 4,
            Self::FiveLevel => 5,
        }
    }

    pub const fn virtual_address_bits(self) -> u8 {
        match self {
            Self::FourLevel => 48,
            Self::FiveLevel => 57,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PagingCapabilities {
    physical_address_bits: u8,
    five_level_paging: bool,
    no_execute: bool,
    global_pages: bool,
}

impl PagingCapabilities {
    pub fn __sios_x86_64_detect_paging_capabilities() -> Result<Self, PageTableError> {
        use core::arch::x86_64::{__cpuid, __cpuid_count};

        let max_extended_leaf = __cpuid(0x8000_0000).eax;

        if max_extended_leaf < 0x8000_0008 {
            return Err(PageTableError::InvalidPhysicalAddressWidth);
        }

        let physical_address_bits = (__cpuid(0x8000_0008).eax & 0xFF) as u8;

        validate_physical_address_width(physical_address_bits)?;

        let max_basic_leaf = unsafe { __cpuid(0) }.eax;

        let five_level_paging = if max_basic_leaf >= 7 {
            unsafe { __cpuid_count(7, 0) }.ecx & (1 << 16) != 0
        } else {
            false
        };

        let no_execute = if max_extended_leaf >= 0x8000_0001 {
            unsafe { __cpuid(0x8000_0001) }.edx & (1 << 20) != 0
        } else {
            false
        };

        let global_pages = if max_basic_leaf >= 1 {
            unsafe { __cpuid(1) }.edx & (1 << 13) != 0
        } else {
            false
        };

        Ok(Self {
            physical_address_bits,
            five_level_paging,
            no_execute,
            global_pages,
        })
    }

    pub const fn physical_address_bits(&self) -> u8 {
        self.physical_address_bits
    }

    pub const fn supports_five_level_paging(&self) -> bool {
        self.five_level_paging
    }

    pub const fn supports_no_execute(&self) -> bool {
        self.no_execute
    }

    pub const fn supports_global_pages(&self) -> bool {
        self.global_pages
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PageTableFlags(u64);

impl PageTableFlags {
    pub const EMPTY: Self = Self(0);

    pub const WRITABLE: Self = Self(ENTRY_WRITABLE);

    pub const USER_ACCESSIBLE: Self = Self(ENTRY_USER);

    pub const WRITE_THROUGH: Self = Self(ENTRY_WRITE_THROUGH);

    pub const CACHE_DISABLE: Self = Self(ENTRY_CACHE_DISABLE);

    pub const GLOBAL: Self = Self(ENTRY_GLOBAL);

    pub const NO_EXECUTE: Self = Self(ENTRY_NO_EXECUTE);

    pub const fn from_bits(bits: u64) -> Option<Self> {
        if bits & !LEAF_FLAGS_MASK == 0 {
            Some(Self(bits))
        } else {
            None
        }
    }

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct PageTableEntry(u64);

impl PageTableEntry {
    pub const EMPTY: Self = Self(0);

    pub const fn raw(self) -> u64 {
        self.0
    }

    pub const fn is_present(self) -> bool {
        self.0 & ENTRY_PRESENT != 0
    }

    pub const fn is_large_page(self) -> bool {
        self.0 & ENTRY_HUGE_PAGE != 0
    }

    pub const fn flags(self) -> PageTableFlags {
        PageTableFlags(self.0 & LEAF_FLAGS_MASK)
    }

    fn physical_address(self, physical_address_bits: u8) -> PhysicalAddress {
        PhysicalAddress::new(self.0 & physical_address_mask(physical_address_bits))
    }

    fn new_table(address: PhysicalAddress) -> Self {
        Self(address.as_u64() | INTERMEDIATE_FLAGS)
    }

    fn new_leaf(address: PhysicalAddress, flags: PageTableFlags) -> Self {
        Self(address.as_u64() | ENTRY_PRESENT | flags.bits())
    }
}

#[derive(Debug)]
#[repr(C, align(4096))]
pub struct PageTable {
    entries: [PageTableEntry; PAGE_TABLE_ENTRIES],
}

impl PageTable {
    pub const fn zeroed() -> Self {
        Self {
            entries: [PageTableEntry::EMPTY; PAGE_TABLE_ENTRIES],
        }
    }

    pub fn entry(&self, index: usize) -> Option<PageTableEntry> {
        self.entries.get(index).copied()
    }

    pub const fn entries(&self) -> &[PageTableEntry; PAGE_TABLE_ENTRIES] {
        &self.entries
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageTableStorageError {
    OutOfMemory,
    CapacityExceeded,
    InvalidFrame,
    FrameNotFound,
    FirmwareFailure,
}

pub trait PageTableStorage {
    fn allocate_zeroed_table(&mut self) -> Result<PhysicalAddress, PageTableStorageError>;

    fn table(&self, address: PhysicalAddress) -> Result<&PageTable, PageTableStorageError>;

    fn table_mut(
        &mut self,
        address: PhysicalAddress,
    ) -> Result<&mut PageTable, PageTableStorageError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageTableError {
    InvalidPhysicalAddressWidth,

    InvalidVirtualAddress,
    UnalignedVirtualAddress,

    UnalignedPhysicalAddress,
    PhysicalAddressOutOfRange,

    EmptyRange,
    UnalignedRange,

    AddressOverflow,

    TableNotZeroed,
    CorruptEntry,
    UnsupportedLargePage,

    AlreadyMapped,

    TableCountOverflow,

    Storage(PageTableStorageError),
}

impl From<PageTableStorageError> for PageTableError {
    fn from(error: PageTableStorageError) -> Self {
        Self::Storage(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageTableTranslation {
    physical_address: PhysicalAddress,
    flags: PageTableFlags,
}

impl PageTableTranslation {
    pub const fn physical_address(self) -> PhysicalAddress {
        self.physical_address
    }

    pub const fn flags(self) -> PageTableFlags {
        self.flags
    }
}

#[derive(Debug)]
pub struct PageTableBuilder {
    root: PhysicalAddress,
    mode: PagingMode,
    physical_address_bits: u8,
    table_count: usize,
}

impl PageTableBuilder {
    pub fn new<S: PageTableStorage>(
        storage: &mut S,
        mode: PagingMode,
        physical_address_bits: u8,
    ) -> Result<Self, PageTableError> {
        validate_physical_address_width(physical_address_bits)?;

        let root = storage.allocate_zeroed_table()?;

        validate_table_frame(root, physical_address_bits)?;
        validate_zeroed_table(storage, root)?;

        Ok(Self {
            root,
            mode,
            physical_address_bits,
            table_count: 1,
        })
    }

    pub fn map_page<S: PageTableStorage>(
        &mut self,
        storage: &mut S,
        virtual_address: u64,
        physical_address: PhysicalAddress,
        flags: PageTableFlags,
    ) -> Result<(), PageTableError> {
        if virtual_address % PAGE_SIZE != 0 {
            return Err(PageTableError::UnalignedVirtualAddress);
        }

        if !is_canonical(virtual_address, self.mode.virtual_address_bits()) {
            return Err(PageTableError::InvalidVirtualAddress);
        }

        validate_table_frame(physical_address, self.physical_address_bits)?;

        let mut current_table = self.root;

        for level in (1..self.mode.level_count()).rev() {
            let shift = PAGE_SHIFT + INDEX_BITS * u32::from(level);

            let index = ((virtual_address >> shift) & 0x1FF) as usize;

            let entry = storage.table(current_table)?.entries[index];

            if entry.is_present() {
                if entry.is_large_page() {
                    return Err(PageTableError::UnsupportedLargePage);
                }

                let next_table = entry.physical_address(self.physical_address_bits);

                validate_table_frame(next_table, self.physical_address_bits)?;

                let _ = storage.table(next_table)?;

                current_table = next_table;
                continue;
            }

            if entry.raw() != 0 {
                return Err(PageTableError::CorruptEntry);
            }

            let next_count = self
                .table_count
                .checked_add(1)
                .ok_or(PageTableError::TableCountOverflow)?;

            let next_table = storage.allocate_zeroed_table()?;

            validate_table_frame(next_table, self.physical_address_bits)?;

            validate_zeroed_table(storage, next_table)?;

            storage.table_mut(current_table)?.entries[index] =
                PageTableEntry::new_table(next_table);

            self.table_count = next_count;
            current_table = next_table;
        }

        let leaf_index = ((virtual_address >> PAGE_SHIFT) & 0x1FF) as usize;

        let old_leaf = storage.table(current_table)?.entries[leaf_index];

        if old_leaf.is_present() {
            return Err(PageTableError::AlreadyMapped);
        }

        if old_leaf.raw() != 0 {
            return Err(PageTableError::CorruptEntry);
        }

        storage.table_mut(current_table)?.entries[leaf_index] =
            PageTableEntry::new_leaf(physical_address, flags);

        Ok(())
    }

    pub fn map_range<S: PageTableStorage>(
        &mut self,
        storage: &mut S,
        virtual_start: u64,
        physical_start: PhysicalAddress,
        length: u64,
        flags: PageTableFlags,
    ) -> Result<(), PageTableError> {
        if length == 0 {
            return Err(PageTableError::EmptyRange);
        }

        if length % PAGE_SIZE != 0 {
            return Err(PageTableError::UnalignedRange);
        }

        if virtual_start % PAGE_SIZE != 0 {
            return Err(PageTableError::UnalignedVirtualAddress);
        }

        if physical_start.as_u64() % PAGE_SIZE != 0 {
            return Err(PageTableError::UnalignedPhysicalAddress);
        }

        let virtual_last = virtual_start
            .checked_add(length - 1)
            .ok_or(PageTableError::AddressOverflow)?;

        validate_canonical_range(
            virtual_start,
            virtual_last,
            self.mode.virtual_address_bits(),
        )?;

        let physical_end = physical_start
            .as_u64()
            .checked_add(length)
            .ok_or(PageTableError::AddressOverflow)?;

        let physical_limit = physical_address_limit(self.physical_address_bits);

        if physical_end > physical_limit {
            return Err(PageTableError::PhysicalAddressOutOfRange);
        }

        let mut offset = 0u64;

        while offset < length {
            let virtual_address = virtual_start
                .checked_add(offset)
                .ok_or(PageTableError::AddressOverflow)?;

            let physical_address = physical_start
                .checked_add(offset)
                .ok_or(PageTableError::AddressOverflow)?;

            self.map_page(storage, virtual_address, physical_address, flags)?;

            offset += PAGE_SIZE;
        }

        Ok(())
    }

    pub fn map_identity_range<S: PageTableStorage>(
        &mut self,
        storage: &mut S,
        start: PhysicalAddress,
        length: u64,
        flags: PageTableFlags,
    ) -> Result<(), PageTableError> {
        self.map_range(storage, start.as_u64(), start, length, flags)
    }

    pub fn translate<S: PageTableStorage>(
        &self,
        storage: &S,
        virtual_address: u64,
    ) -> Result<Option<PageTableTranslation>, PageTableError> {
        if !is_canonical(virtual_address, self.mode.virtual_address_bits()) {
            return Err(PageTableError::InvalidVirtualAddress);
        }

        let mut current_table = self.root;

        for level in (1..self.mode.level_count()).rev() {
            let shift = PAGE_SHIFT + INDEX_BITS * u32::from(level);

            let index = ((virtual_address >> shift) & 0x1FF) as usize;

            let entry = storage.table(current_table)?.entries[index];

            if !entry.is_present() {
                return Ok(None);
            }

            if entry.is_large_page() {
                return Err(PageTableError::UnsupportedLargePage);
            }

            let next_table = entry.physical_address(self.physical_address_bits);

            validate_table_frame(next_table, self.physical_address_bits)?;

            let _ = storage.table(next_table)?;

            current_table = next_table;
        }

        let leaf_index = ((virtual_address >> PAGE_SHIFT) & 0x1FF) as usize;

        let leaf = storage.table(current_table)?.entries[leaf_index];

        if !leaf.is_present() {
            return Ok(None);
        }

        let physical_base = leaf.physical_address(self.physical_address_bits);

        validate_table_frame(physical_base, self.physical_address_bits)?;

        let offset = virtual_address & (PAGE_SIZE - 1);

        let physical_address = physical_base
            .checked_add(offset)
            .ok_or(PageTableError::AddressOverflow)?;

        Ok(Some(PageTableTranslation {
            physical_address,
            flags: leaf.flags(),
        }))
    }

    pub const fn root_address(&self) -> PhysicalAddress {
        self.root
    }

    pub const fn mode(&self) -> PagingMode {
        self.mode
    }

    pub const fn physical_address_bits(&self) -> u8 {
        self.physical_address_bits
    }

    pub const fn table_count(&self) -> usize {
        self.table_count
    }
}

fn validate_zeroed_table<S: PageTableStorage>(
    storage: &S,
    address: PhysicalAddress,
) -> Result<(), PageTableError> {
    let table = storage.table(address)?;

    if table.entries.iter().any(|entry| entry.raw() != 0) {
        return Err(PageTableError::TableNotZeroed);
    }

    Ok(())
}

fn validate_physical_address_width(bits: u8) -> Result<(), PageTableError> {
    if !(MIN_PHYSICAL_ADDRESS_BITS..=MAX_PHYSICAL_ADDRESS_BITS).contains(&bits) {
        return Err(PageTableError::InvalidPhysicalAddressWidth);
    }

    Ok(())
}

fn validate_table_frame(
    address: PhysicalAddress,
    physical_address_bits: u8,
) -> Result<(), PageTableError> {
    let raw = address.as_u64();

    if raw % PAGE_SIZE != 0 {
        return Err(PageTableError::UnalignedPhysicalAddress);
    }

    if raw >= physical_address_limit(physical_address_bits) {
        return Err(PageTableError::PhysicalAddressOutOfRange);
    }

    Ok(())
}

fn physical_address_limit(bits: u8) -> u64 {
    1u64 << bits
}

fn physical_address_mask(bits: u8) -> u64 {
    (physical_address_limit(bits) - 1) & TABLE_ADDRESS_MASK
}

fn is_canonical(address: u64, virtual_address_bits: u8) -> bool {
    let lower_mask = (1u64 << virtual_address_bits) - 1;
    let upper_mask = !lower_mask;
    let sign_bit = 1u64 << (virtual_address_bits - 1);

    if address & sign_bit == 0 {
        address & upper_mask == 0
    } else {
        address & upper_mask == upper_mask
    }
}

fn validate_canonical_range(
    start: u64,
    end: u64,
    virtual_address_bits: u8,
) -> Result<(), PageTableError> {
    if !is_canonical(start, virtual_address_bits) || !is_canonical(end, virtual_address_bits) {
        return Err(PageTableError::InvalidVirtualAddress);
    }

    let sign_bit = 1u64 << (virtual_address_bits - 1);

    if (start & sign_bit) != (end & sign_bit) {
        return Err(PageTableError::InvalidVirtualAddress);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    struct MockPageTableStorage {
        next_frame: u64,
        frames: Vec<(PhysicalAddress, PageTable)>,
    }

    impl MockPageTableStorage {
        fn new() -> Self {
            Self {
                next_frame: 0x100000,
                frames: Vec::new(),
            }
        }

        fn table_at(&self, address: PhysicalAddress) -> Option<&PageTable> {
            self.frames
                .iter()
                .find(|(frame, _)| *frame == address)
                .map(|(_, table)| table)
        }
    }

    impl PageTableStorage for MockPageTableStorage {
        fn allocate_zeroed_table(&mut self) -> Result<PhysicalAddress, PageTableStorageError> {
            self.frames
                .try_reserve(1)
                .map_err(|_| PageTableStorageError::OutOfMemory)?;

            let address = PhysicalAddress::new(self.next_frame);

            self.next_frame = self
                .next_frame
                .checked_add(PAGE_SIZE)
                .ok_or(PageTableStorageError::OutOfMemory)?;

            self.frames.push((address, PageTable::zeroed()));

            Ok(address)
        }

        fn table(&self, address: PhysicalAddress) -> Result<&PageTable, PageTableStorageError> {
            self.table_at(address)
                .ok_or(PageTableStorageError::FrameNotFound)
        }

        fn table_mut(
            &mut self,
            address: PhysicalAddress,
        ) -> Result<&mut PageTable, PageTableStorageError> {
            self.frames
                .iter_mut()
                .find(|(frame, _)| *frame == address)
                .map(|(_, table)| table)
                .ok_or(PageTableStorageError::FrameNotFound)
        }
    }

    #[test]
    fn four_level_builder_maps_and_translates_pages() {
        let mut storage = MockPageTableStorage::new();

        let mut builder = PageTableBuilder::new(&mut storage, PagingMode::FourLevel, 48).unwrap();

        let flags = PageTableFlags::WRITABLE.union(PageTableFlags::NO_EXECUTE);

        builder
            .map_page(
                &mut storage,
                0x0000_0000_0040_0000,
                PhysicalAddress::new(0x0020_0000),
                flags,
            )
            .unwrap();

        assert_eq!(builder.table_count(), 4);

        let translation = builder
            .translate(&storage, 0x0000_0000_0040_0123)
            .unwrap()
            .unwrap();

        assert_eq!(translation.physical_address().as_u64(), 0x0020_0123,);

        assert!(translation.flags().contains(PageTableFlags::WRITABLE));
        assert!(translation.flags().contains(PageTableFlags::NO_EXECUTE));
    }

    #[test]
    fn five_level_builder_creates_pml5_hierarchy() {
        let mut storage = MockPageTableStorage::new();

        let mut builder = PageTableBuilder::new(&mut storage, PagingMode::FiveLevel, 48).unwrap();

        builder
            .map_page(
                &mut storage,
                0x0001_2345_6789_A000,
                PhysicalAddress::new(0x0040_0000),
                PageTableFlags::WRITABLE,
            )
            .unwrap();

        assert_eq!(builder.table_count(), 5);

        let translation = builder
            .translate(&storage, 0x0001_2345_6789_A000)
            .unwrap()
            .unwrap();

        assert_eq!(
            translation.physical_address(),
            PhysicalAddress::new(0x0040_0000),
        );
    }

    #[test]
    fn intermediate_tables_are_reused() {
        let mut storage = MockPageTableStorage::new();

        let mut builder = PageTableBuilder::new(&mut storage, PagingMode::FourLevel, 48).unwrap();

        builder
            .map_page(
                &mut storage,
                0x400000,
                PhysicalAddress::new(0x800000),
                PageTableFlags::WRITABLE,
            )
            .unwrap();

        builder
            .map_page(
                &mut storage,
                0x401000,
                PhysicalAddress::new(0x801000),
                PageTableFlags::WRITABLE,
            )
            .unwrap();

        assert_eq!(builder.table_count(), 4);
    }

    #[test]
    fn duplicate_virtual_mapping_is_rejected() {
        let mut storage = MockPageTableStorage::new();

        let mut builder = PageTableBuilder::new(&mut storage, PagingMode::FourLevel, 48).unwrap();

        builder
            .map_page(
                &mut storage,
                0x400000,
                PhysicalAddress::new(0x800000),
                PageTableFlags::WRITABLE,
            )
            .unwrap();

        assert_eq!(
            builder.map_page(
                &mut storage,
                0x400000,
                PhysicalAddress::new(0x900000),
                PageTableFlags::WRITABLE,
            ),
            Err(PageTableError::AlreadyMapped),
        );
    }

    #[test]
    fn noncanonical_virtual_addresses_are_rejected() {
        let mut storage = MockPageTableStorage::new();

        let mut builder = PageTableBuilder::new(&mut storage, PagingMode::FourLevel, 48).unwrap();

        assert_eq!(
            builder.map_page(
                &mut storage,
                0x0000_8000_0000_0000,
                PhysicalAddress::new(0x800000),
                PageTableFlags::WRITABLE,
            ),
            Err(PageTableError::InvalidVirtualAddress),
        );
    }

    #[test]
    fn page_table_has_hardware_page_size_and_alignment() {
        assert_eq!(core::mem::size_of::<PageTable>(), PAGE_SIZE as usize,);

        assert_eq!(core::mem::align_of::<PageTable>(), PAGE_SIZE as usize,);
    }
}
