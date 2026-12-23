use crate::boot::{
    BootParams, BootParamsBuilder, InitrdPlacement, KernelCommandLine, KernelPlacement, PAGE_SIZE,
    PhysicalAddress, SetupHeader, UefiPageBuffer,
};

use crate::runtime::error::{RuntimeContext, RuntimeError, RuntimeResult};

use super::{
    BootBuffers, E820_EXTENSION_PAGES, NativeBootRequest, STACK_PAGES, memory::BootMemory,
};

pub(super) struct Placement {
    pub buffers: BootBuffers,

    pub params: BootParams,

    pub entry: PhysicalAddress,

    pub stack_top: u64,
}

pub(super) fn __sios_x86_64_place(
    memory: &mut BootMemory,
    request: &NativeBootRequest,
    header: &SetupHeader,
    command: &KernelCommandLine,
    rsdp: Option<PhysicalAddress>,
) -> RuntimeResult<Placement> {
    let command_bytes = command.as_bytes_with_nul();

    let command_pages = (command_bytes.len() as u64).div_ceil(PAGE_SIZE).max(1);

    let maximum = if header.supports_above_4g() {
        None
    } else {
        Some(PhysicalAddress::new(1u64 << 32))
    };

    let mut command_line = memory.__sios_uefi_allocate(command_pages, maximum)?;

    command_line.as_mut_slice()[..command_bytes.len()].copy_from_slice(command_bytes);

    let zero_page = memory.__sios_uefi_allocate(1, maximum)?;

    let stack = memory.__sios_uefi_allocate(STACK_PAGES, None)?;

    let e820_extension = memory.__sios_uefi_allocate(E820_EXTENSION_PAGES, maximum)?;

    let kernel = KernelPlacement::allocate(&request.kernel, header, &mut memory.allocator)
        .context("Kernel placement failed")?;

    let initrd = if request.initrd.is_empty() {
        None
    } else {
        Some(
            InitrdPlacement::allocate(&request.initrd, header, &mut memory.allocator)
                .context("Initrd placement failed")?,
        )
    };

    let mut kernel_pages =
        UefiPageBuffer::__sios_uefi_allocate_at(kernel.load_address(), kernel.page_count())
            .context("Cannot reserve Linux kernel pages")?;

    let mut initrd_pages = initrd
        .as_ref()
        .map(|placement| {
            UefiPageBuffer::__sios_uefi_allocate_at(placement.address(), placement.page_count())
        })
        .transpose()
        .context("Cannot reserve Linux initrd pages")?;

    kernel
        .copy_into(&request.kernel, kernel_pages.as_mut_slice())
        .context("Kernel copy failed")?;

    if let (Some(placement), Some(buffer)) = (initrd.as_ref(), initrd_pages.as_mut()) {
        placement
            .copy_into(&request.initrd, buffer.as_mut_slice())
            .context("Initrd copy failed")?;

        if placement.address() != buffer.physical_address() {
            return Err(RuntimeError::invalid("Initrd physical address mismatch"));
        }
    }

    let mut params =
        BootParamsBuilder::new(&request.kernel, header).context("Cannot initialize boot_params")?;

    let alignment = u32::try_from(kernel.alignment())
        .map_err(|_| RuntimeError::invalid("Invalid kernel alignment"))?;

    params
        .set_kernel_placement(kernel.load_address(), alignment)
        .context("Cannot configure kernel placement")?;

    params
        .set_command_line_address(command_line.physical_address())
        .context("Cannot configure command line")?;

    params.set_acpi_rsdp_address(rsdp);

    let (initrd_address, initrd_size) = match &initrd {
        Some(placement) => (placement.address(), placement.image_size() as u64),

        None => (PhysicalAddress::NULL, 0),
    };

    params
        .set_initrd(initrd_address, initrd_size)
        .context("Cannot configure initrd")?;

    let params = params.build();

    if params.sentinel() != 0
        || params.boot_signature() != 0xAA55
        || params.command_line_address() != command_line.physical_address()
        || params.initrd_address() != initrd_address
        || params.initrd_size() != initrd_size
    {
        return Err(RuntimeError::invalid("Linux boot_params mismatch"));
    }

    let entry = kernel.entry_point().context("Invalid Linux entry point")?;

    let start = kernel.load_address().as_u64();

    let end = start
        .checked_add(kernel.allocation_size())
        .ok_or_else(|| RuntimeError::invalid("Kernel range overflow"))?;

    if !(start..end).contains(&entry.as_u64()) {
        return Err(RuntimeError::invalid(
            "Linux entry outside kernel allocation",
        ));
    }

    let stack_top = stack
        .physical_address()
        .as_u64()
        .checked_add(stack.byte_len() as u64)
        .ok_or_else(|| RuntimeError::invalid("Transition stack overflow"))?;

    if stack_top == 0 || stack_top % 16 != 0 {
        return Err(RuntimeError::invalid("Invalid transition stack alignment"));
    }

    Ok(Placement {
        buffers: BootBuffers {
            kernel: kernel_pages,
            initrd: initrd_pages,
            zero_page,
            command_line,
            stack,
            e820_extension,
        },

        params,
        entry,
        stack_top,
    })
}
