use crate::boot::{KernelCommandLine, LinuxKernelImage, PAGE_SIZE, PhysicalAddress};

use crate::boot::x86_64::{linux::handoff, serial, uefi};

use crate::runtime::error::{RuntimeContext, RuntimeError, RuntimeResult};

use super::{
    MappedRange, NativeBootRequest, PreparedHandoff, memory::BootMemory, paging, placement,
};

fn __sios_uefi_soft_reserve(command_line: &str) -> bool {
    !command_line
        .split_ascii_whitespace()
        .take_while(|argument| *argument != "--")
        .filter_map(|argument| argument.strip_prefix("efi="))
        .any(|options| options.split(',').any(|option| option == "nosoftreserve"))
}

pub(super) fn __sios_x86_64_aligned_range(
    address: PhysicalAddress,
    length: u64,
) -> RuntimeResult<MappedRange> {
    if length == 0 {
        return Err(RuntimeError::invalid("Empty physical range"));
    }

    let base = address.as_u64();

    let start = base & !(PAGE_SIZE - 1);

    let end = base
        .checked_add(length)
        .and_then(|value| value.checked_add(PAGE_SIZE - 1))
        .ok_or_else(|| RuntimeError::invalid("Physical range overflow"))?
        & !(PAGE_SIZE - 1);

    Ok(MappedRange {
        start: PhysicalAddress::new(start),
        length: end - start,
    })
}

pub(super) fn __sios_x86_64_prepare(request: NativeBootRequest) -> RuntimeResult<PreparedHandoff> {
    let image = LinuxKernelImage::parse(&request.kernel).context("Cannot parse Linux bzImage")?;

    image
        .validate_native_x86_64()
        .context("Unsupported Linux kernel")?;

    let capabilities = image.capabilities();

    serial::write_line(format_args!(
        "[LINUX] Boot protocol {}.{} ({:?})",
        capabilities.version.major(),
        capabilities.version.minor(),
        capabilities.compatibility,
    ));

    serial::write_line(format_args!(
        "[LINUX] 64bit={} relocatable={} above4g={} la57={}",
        capabilities.kernel_64bit,
        capabilities.relocatable,
        capabilities.above_4g,
        capabilities.five_level_paging,
    ));

    if capabilities.is_extended() {
        serial::write_line(format_args!(
            "[LINUX] Extended protocol detected. \
            Using known compatible boot fields.",
        ));
    }

    let header = image.header();

    let soft_reserve = __sios_uefi_soft_reserve(&request.command_line);

    let command = KernelCommandLine::new(&request.command_line, header)
        .context("Invalid Linux command line")?;

    let mut memory = BootMemory::__sios_uefi_capture()?;

    let rsdp_info = match uefi::__sios_uefi_find_acpi_rsdp(&memory.map) {
        Ok(info) => info,

        Err(error) => {
            serial::write_line(format_args!("[ACPI][WARN] {:?}", error,));

            None
        }
    };

    let rsdp_address = rsdp_info.map(|info| info.address());

    let rsdp = rsdp_info
        .map(|info| __sios_x86_64_aligned_range(info.address(), info.length()))
        .transpose()?;

    if let Some(range) = rsdp {
        if !memory.map.covers_range(range.start.as_u64(), range.length) {
            return Err(RuntimeError::invalid("ACPI RSDP outside UEFI map"));
        }
    }

    let (start, length) =
        handoff::__sios_x86_64_linux_handoff_region().context("Invalid handoff trampoline")?;

    let trampoline = MappedRange { start, length };

    if !memory
        .map
        .covers_range(trampoline.start.as_u64(), trampoline.length)
    {
        return Err(RuntimeError::invalid("Trampoline outside UEFI map"));
    }

    let placement =
        placement::__sios_x86_64_place(&mut memory, &request, header, &command, rsdp_address)?;

    drop(request);
    drop(command);
    drop(memory);

    let (tables, cr3) = paging::__sios_x86_64_build(header, &placement.buffers, rsdp, trampoline)?;

    Ok(PreparedHandoff {
        params: placement.params,
        buffers: placement.buffers,

        tables,

        rsdp,
        trampoline,

        cr3,
        entry: placement.entry,
        stack_top: placement.stack_top,

        soft_reserve,
    })
}
