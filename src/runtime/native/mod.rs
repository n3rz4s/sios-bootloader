mod handoff;
mod memory;
mod paging;
mod placement;
mod prepare;
mod request;
mod validate;

use crate::boot::{
    BootParams, E820Map, PAGE_SIZE, PhysicalAddress, UefiMemoryMapSnapshot, UefiPageBuffer,
    UefiPageTableMemory,
};

use crate::boot::x86_64::linux::protocol::{
    E820_ENTRY_SIZE, E820_MAX_ENTRIES, SETUP_DATA_HEADER_SIZE,
};

use super::error::{RuntimeContext, RuntimeResult};

pub(super) use request::NativeBootRequest;

const MAP_CAPACITY: usize = 4096;

const MAX_PHYSICAL_ALLOCATIONS: usize = 8;

const MAX_PAGE_TABLE_FRAMES: usize = 2048;

const STACK_PAGES: u64 = 4;

const E820_EXTENSION_BYTES: usize =
    SETUP_DATA_HEADER_SIZE + (MAP_CAPACITY - E820_MAX_ENTRIES) * E820_ENTRY_SIZE;

const E820_EXTENSION_PAGES: u64 = (E820_EXTENSION_BYTES as u64).div_ceil(PAGE_SIZE);

#[derive(Debug, Clone, Copy)]
struct MappedRange {
    start: PhysicalAddress,

    length: u64,
}

impl MappedRange {
    fn from_buffer(buffer: &UefiPageBuffer) -> Self {
        Self {
            start: buffer.physical_address(),
            length: buffer.byte_len() as u64,
        }
    }
}

struct BootBuffers {
    kernel: UefiPageBuffer,

    initrd: Option<UefiPageBuffer>,

    zero_page: UefiPageBuffer,

    command_line: UefiPageBuffer,

    stack: UefiPageBuffer,

    e820_extension: UefiPageBuffer,
}

impl BootBuffers {
    fn ranges(&self) -> impl Iterator<Item = (&'static str, MappedRange)> {
        [
            ("Kernel", Some(&self.kernel)),
            ("Initrd", self.initrd.as_ref()),
            ("Zero page", Some(&self.zero_page)),
            ("Command line", Some(&self.command_line)),
            ("Stack", Some(&self.stack)),
            ("E820 extension", Some(&self.e820_extension)),
        ]
        .into_iter()
        .filter_map(|(name, buffer)| buffer.map(|buffer| (name, MappedRange::from_buffer(buffer))))
    }
}

struct PreparedHandoff {
    params: BootParams,

    buffers: BootBuffers,

    tables: UefiPageTableMemory,

    rsdp: Option<MappedRange>,

    trampoline: MappedRange,

    cr3: PhysicalAddress,

    entry: PhysicalAddress,

    stack_top: u64,

    soft_reserve: bool,
}

struct FinalMaps {
    firmware: UefiMemoryMapSnapshot,

    e820: E820Map,
}

impl FinalMaps {
    fn new() -> RuntimeResult<Self> {
        Ok(Self {
            firmware: UefiMemoryMapSnapshot::with_capacity(MAP_CAPACITY)
                .context("Cannot reserve final UEFI map")?,

            e820: E820Map::with_capacity(MAP_CAPACITY).context("Cannot reserve final E820 map")?,
        })
    }
}

pub(super) fn boot(request: NativeBootRequest) -> RuntimeResult<core::convert::Infallible> {
    let maps = FinalMaps::new()?;

    let prepared = prepare::__sios_x86_64_prepare(request)?;

    handoff::__sios_x86_64_commit(prepared, maps)
}
