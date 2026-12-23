use core::{fmt, mem::ManuallyDrop};

use uefi::mem::memory_map::MemoryMap;

use crate::boot::{BootParams, PhysicalAddress};

use crate::boot::x86_64::{
    cpu,
    linux::{
        __sios_linux_write_e820_extension, handoff::__sios_x86_64_linux_handoff,
        protocol::E820_MAX_ENTRIES,
    },
    serial, uefi as firmware,
};

use super::{FinalMaps, PreparedHandoff, validate};

#[cold]
fn __sios_x86_64_fatal(message: fmt::Arguments<'_>) -> ! {
    serial::write_line(message);

    unsafe {
        cpu::__sios_x86_64_halt();
    }
}

pub(super) fn __sios_x86_64_commit(prepared: PreparedHandoff, maps: FinalMaps) -> ! {
    serial::write_line(format_args!("[HANDOFF] Native Linux prepared",));

    /*
     * The following objects own resources whose destructors depend on UEFI
     * Boot Services, including firmware-managed memory allocations, protocol
     * interfaces, and other resources acquired during the boot process.
     *
     * Once ExitBootServices() succeeds, UEFI Boot Services are permanently
     * unavailable. Any subsequent invocation of a firmware-dependent destructor
     * may result in memory corruption, processor exceptions, or an unrecoverable
     * system halt.
     *
     * Automatic destruction of these objects is intentionally suppressed
     * to preserve the integrity of the transition from the UEFI execution
     * environment to native kernel execution.
     */

    let mut prepared = ManuallyDrop::new(prepared);

    let mut maps = ManuallyDrop::new(maps);

    serial::write_line(format_args!("[HANDOFF] ExitBootServices",));

    let final_map = ManuallyDrop::new(unsafe { firmware::__sios_uefi_exit_boot_services() });

    serial::write_line(format_args!("[HANDOFF] Firmware services terminated",));

    let prepared = &mut *prepared;

    let maps = &mut *maps;

    if let Err(error) = maps.firmware.capture(final_map.entries()) {
        __sios_x86_64_fatal(format_args!("[FATAL] Final UEFI map: {:?}", error,));
    }

    if let Err(error) = validate::__sios_x86_64_validate_final_map(&maps.firmware, prepared) {
        __sios_x86_64_fatal(format_args!("[FATAL] Handoff validation: {}", error,));
    }

    if let Err(error) = maps
        .e820
        .build_from_uefi_map(&maps.firmware, prepared.soft_reserve)
    {
        __sios_x86_64_fatal(format_args!("[FATAL] E820 construction: {:?}", error,));
    }

    if maps.e820.is_empty() {
        __sios_x86_64_fatal(format_args!("[FATAL] Empty E820 map",));
    }

    let entries = maps.e820.entries();

    let inline_count = entries.len().min(E820_MAX_ENTRIES);

    let (inline, extended) = entries.split_at(inline_count);

    if let Err(error) = prepared.params.set_e820_entries(inline) {
        __sios_x86_64_fatal(format_args!("[FATAL] Inline E820: {:?}", error,));
    }

    let extension_address = if extended.is_empty() {
        PhysicalAddress::NULL
    } else {
        let extension = &mut prepared.buffers.e820_extension;

        if let Err(error) = __sios_linux_write_e820_extension(extension.as_mut_slice(), extended) {
            __sios_x86_64_fatal(format_args!("[FATAL] SETUP_E820_EXT: {:?}", error,));
        }

        extension.physical_address()
    };

    if let Err(error) = prepared.params.set_setup_data_address(extension_address) {
        __sios_x86_64_fatal(format_args!("[FATAL] setup_data: {:?}", error,));
    }

    if let Err(error) = prepared.params.validate_for_handoff() {
        __sios_x86_64_fatal(format_args!("[FATAL] boot_params: {:?}", error,));
    }

    let zero_page = &mut prepared.buffers.zero_page;

    let Some(destination) = zero_page.as_mut_slice().get_mut(..BootParams::SIZE) else {
        __sios_x86_64_fatal(format_args!("[FATAL] Zero page too small",));
    };

    destination.copy_from_slice(prepared.params.as_bytes());

    let cr3 = prepared.cr3.as_u64();

    let entry = prepared.entry.as_u64();

    let params = zero_page.physical_address().as_u64();

    let stack = prepared.stack_top;

    serial::write_line(format_args!(
        "[HANDOFF] E820 inline={} extended={}",
        inline.len(),
        extended.len(),
    ));

    serial::write_line(format_args!("[HANDOFF] CR3={:#018x}", cr3,));

    serial::write_line(format_args!("[HANDOFF] ENTRY={:#018x}", entry,));

    serial::write_line(format_args!("[HANDOFF] PARAMS={:#018x}", params,));

    serial::write_line(format_args!("[HANDOFF] STACK={:#018x}", stack,));

    unsafe { __sios_x86_64_linux_handoff(cr3, entry, params, stack) }
}
