use crate::boot::{
    PAGE_SIZE, PageTableBuilder, PageTableFlags, PagingCapabilities, PagingMode, PhysicalAddress,
    SetupHeader, UefiPageTableMemory,
};

use crate::boot::x86_64::{cpu, serial};

use crate::runtime::error::{RuntimeContext, RuntimeError, RuntimeResult};

use super::{BootBuffers, MAX_PAGE_TABLE_FRAMES, MappedRange};

const CR4_PAE: u64 = 1 << 5;

const CR4_LA57: u64 = 1 << 12;

const LEGACY_LOW_MEMORY_END: u64 = 0xA0000;

fn __sios_x86_64_paging_mode(
    capabilities: &PagingCapabilities,
    header: &SetupHeader,
) -> RuntimeResult<PagingMode> {
    let cr4 = unsafe { cpu::__sios_x86_64_read_cr4() };

    if cr4 & CR4_PAE == 0 {
        return Err(RuntimeError::invalid("UEFI long mode without CR4.PAE"));
    }

    if cr4 & CR4_LA57 == 0 {
        return Ok(PagingMode::FourLevel);
    }

    if !capabilities.supports_five_level_paging() {
        return Err(RuntimeError::invalid("CPU does not support active LA57"));
    }

    if !header.supports_five_level_paging() {
        return Err(RuntimeError::invalid(
            "Linux kernel does not support active LA57",
        ));
    }

    Ok(PagingMode::FiveLevel)
}

fn __sios_x86_64_identity_map(
    builder: &mut PageTableBuilder,
    tables: &mut UefiPageTableMemory,
    label: &'static str,
    range: MappedRange,
    flags: PageTableFlags,
) -> RuntimeResult<()> {
    let start = range.start.as_u64();

    if range.length == 0 || start % PAGE_SIZE != 0 || range.length % PAGE_SIZE != 0 {
        return Err(RuntimeError::invalid("Invalid identity mapping alignment"));
    }

    let end = start
        .checked_add(range.length)
        .ok_or_else(|| RuntimeError::invalid("Identity mapping overflow"))?;

    let mut address = start;

    while address < end {
        let existing = builder
            .translate(tables, address)
            .context("Page translation failed")?;

        let translation = match existing {
            Some(translation) => translation,

            None => {
                builder
                    .map_page(tables, address, PhysicalAddress::new(address), flags)
                    .context("Identity mapping failed")?;

                builder
                    .translate(tables, address)
                    .context("Mapping verification failed")?
                    .ok_or_else(|| RuntimeError::invalid("Missing identity mapping"))?
            }
        };

        if translation.physical_address().as_u64() != address
            || !translation.flags().contains(flags)
        {
            serial::write_line(format_args!(
                "[PAGING] {} mismatch at {:#x}",
                label, address,
            ));

            return Err(RuntimeError::invalid("Identity mapping mismatch"));
        }

        address += PAGE_SIZE;
    }

    Ok(())
}

pub(super) fn __sios_x86_64_build(
    header: &SetupHeader,
    buffers: &BootBuffers,
    rsdp: Option<MappedRange>,
    trampoline: MappedRange,
) -> RuntimeResult<(UefiPageTableMemory, PhysicalAddress)> {
    let capabilities = PagingCapabilities::__sios_x86_64_detect_paging_capabilities()
        .context("Cannot detect CPU paging capabilities")?;

    let mode = __sios_x86_64_paging_mode(&capabilities, header)?;

    let mut tables = UefiPageTableMemory::with_capacity(MAX_PAGE_TABLE_FRAMES)
        .context("Cannot allocate page table storage")?;

    let mut builder =
        PageTableBuilder::new(&mut tables, mode, capabilities.physical_address_bits())
            .context("Cannot create page table root")?;

    __sios_x86_64_identity_map(
        &mut builder,
        &mut tables,
        "Legacy low memory",
        MappedRange {
            start: PhysicalAddress::NULL,
            length: LEGACY_LOW_MEMORY_END,
        },
        PageTableFlags::WRITABLE,
    )?;

    for (name, range) in buffers.ranges() {
        __sios_x86_64_identity_map(
            &mut builder,
            &mut tables,
            name,
            range,
            PageTableFlags::WRITABLE,
        )?;
    }

    if let Some(rsdp) = rsdp {
        __sios_x86_64_identity_map(
            &mut builder,
            &mut tables,
            "ACPI RSDP",
            rsdp,
            PageTableFlags::EMPTY,
        )?;
    }

    __sios_x86_64_identity_map(
        &mut builder,
        &mut tables,
        "Linux trampoline",
        trampoline,
        PageTableFlags::EMPTY,
    )?;

    let st = uefi::table::system_table_raw()
        .ok_or_else(|| RuntimeError::invalid("Missing EFI system table"))?;

    let st_size = unsafe { core::mem::size_of_val(st.as_ref()) };

    __sios_x86_64_identity_map(
        &mut builder,
        &mut tables,
        "EFI System Table",
        super::prepare::__sios_x86_64_aligned_range(
            PhysicalAddress::new(st.as_ptr() as u64),
            st_size as u64,
        )?,
        PageTableFlags::EMPTY,
    )?;

    let (address, length) = uefi::system::with_config_table(|entries| {
        (
            entries.as_ptr() as u64,
            core::mem::size_of_val(entries) as u64,
        )
    });

    if length != 0 {
        __sios_x86_64_identity_map(
            &mut builder,
            &mut tables,
            "EFI Configuration Table",
            super::prepare::__sios_x86_64_aligned_range(PhysicalAddress::new(address), length)?,
            PageTableFlags::EMPTY,
        )?;
    }

    let cr3 = builder.root_address();

    Ok((tables, cr3))
}
