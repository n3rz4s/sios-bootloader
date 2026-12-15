use alloc::{format, string::String, vec::Vec};

use core::{cell::RefCell, fmt::Write};

use uefi::{Status, boot, helpers, proto::console::text::Input, system};

use uefi::mem::memory_map::MemoryMap;

use crate::{
    boot::x86_64::linux::{
        __sios_linux_write_e820_extension,
        protocol::{E820_ENTRY_SIZE, E820_MAX_ENTRIES, SETUP_DATA_HEADER_SIZE},
    },
    boot::{
        BootConfig, BootManager, BootParams, BootParamsBuilder, BootTarget, E820Map,
        InitrdPlacement, KernelCommandLine, KernelPlacement, LinuxKernelImage, LinuxNativeTarget,
        MemoryRegion, PAGE_SIZE, PageTableBuilder, PageTableFlags, PagingCapabilities, PagingMode,
        PhysicalAddress, PhysicalPageAllocator, SetupHeader, StorageManager, UefiMemoryMapSnapshot,
        UefiPageBuffer, UefiPageTableMemory,
    },
    firmware,
    graphics::{Color, FrameBuffer, Rect, Renderer},
    input::{InputEvent, read_event},
    ui::{
        Button, Dimension, ElementId, Label, LayoutEngine, LayoutResult, List, PaintError, Panel,
        UiTree, paint, paint_region,
    },
};

const FINAL_MAP_CAPACITY: usize = 4096;

const E820_EXT_MAX_ENTRIES: usize = FINAL_MAP_CAPACITY - E820_MAX_ENTRIES;

const E820_EXT_MAX_BYTES: usize = SETUP_DATA_HEADER_SIZE + E820_EXT_MAX_ENTRIES * E820_ENTRY_SIZE;

const E820_EXT_PAGE_COUNT: u64 = (E820_EXT_MAX_BYTES as u64 + PAGE_SIZE - 1) / PAGE_SIZE;

const UI_CAPACITY: usize = 32;

const BACKGROUND_COLOR: Color = Color::rgb(12, 9, 25);

const NAVIGATION_TEXT: &str = "BOOT CORE READY - ARROWS: NAVIGATE - ENTER: SELECT";

struct BootUi {
    tree: UiTree<UI_CAPACITY>,

    buttons: Vec<ElementId>,

    footer: ElementId,

    manager: BootManager,

    _storage: StorageManager,
}

fn report_error(message: &str, status: Status) {
    crate::boot::x86_64::serial::write_line(format_args!(
        "[SIOS][ERROR] {} (status: {:?})",
        message, status,
    ));

    system::with_stdout(|stdout| {
        let _ = stdout.clear();

        let _ = writeln!(stdout, "SIOS Bootloader");
        let _ = writeln!(stdout, "");
        let _ = writeln!(stdout, "{}", message);
        let _ = writeln!(stdout, "Status: {:?}", status);
    });
}

fn clear_text_console() {
    system::with_stdout(|stdout| {
        let _ = stdout.clear();
    });
}

fn create_boot_button(
    tree: &mut UiTree<UI_CAPACITY>,
    parent: ElementId,
    text: &str,
) -> Option<ElementId> {
    let mut button = Button::new(text).ok()?;

    let style = *button.style();

    button.set_style(style.with_height(Dimension::Pixels(56)).with_font_scale(2));

    tree.create_element(parent, button).ok()
}

fn build_boot_ui(manager: BootManager, storage: StorageManager) -> Option<BootUi> {
    if manager.entries().len() + 6 > UI_CAPACITY {
        return None;
    }

    let mut tree = UiTree::<UI_CAPACITY>::new();

    let root = tree.create_root().ok()?;

    let mut panel_element = Panel::new();

    let panel_style = *panel_element.style();

    panel_element.set_style(panel_style.with_padding(24).with_gap(14));

    let panel = tree.create_element(root, panel_element).ok()?;

    let mut heading = Label::new("SIOS Bootloader").ok()?;

    let heading_style = *heading.style();

    heading.set_style(
        heading_style
            .with_height(Dimension::Pixels(34))
            .with_font_scale(3)
            .with_foreground(Color::WHITE),
    );

    tree.create_element(panel, heading).ok()?;

    let subtitle_text = format!(
        "UEFI Storage: {} volumes / {} devices / {} GPT",
        storage.volume_count(),
        storage.block_device_count(),
        storage.gpt_disk_count(),
    );

    let mut subtitle = Label::new(&subtitle_text).ok()?;

    let subtitle_style = *subtitle.style();

    subtitle.set_style(
        subtitle_style
            .with_height(Dimension::Pixels(24))
            .with_foreground(Color::rgb(170, 155, 195)),
    );

    tree.create_element(panel, subtitle).ok()?;

    let list = tree.create_element(panel, List::new()).ok()?;

    let mut buttons = Vec::with_capacity(manager.entries().len());

    for entry in manager.entries() {
        let button = create_boot_button(&mut tree, list, entry.name())?;

        buttons.push(button);
    }

    let mut footer = Label::new(NAVIGATION_TEXT).ok()?;

    let footer_style = *footer.style();

    footer.set_style(
        footer_style
            .with_height(Dimension::Pixels(18))
            .with_foreground(Color::rgb(137, 124, 158)),
    );

    let footer_id = tree.create_element(panel, footer).ok()?;

    let mut ui = BootUi {
        tree,
        buttons,
        footer: footer_id,
        manager,
        _storage: storage,
    };

    apply_button_styles(&mut ui).ok()?;

    Some(ui)
}

fn apply_button_styles(ui: &mut BootUi) -> Result<(), Status> {
    for index in 0..ui.buttons.len() {
        let button_id = ui.buttons[index];

        let current_style = *ui
            .tree
            .element(button_id)
            .map_err(|_| Status::ABORTED)?
            .style();

        let style = if index == ui.manager.selected_index() {
            current_style
                .with_background(Color::rgba(91, 61, 135, 255))
                .with_opacity(255)
                .with_border(2, 12, Color::rgba(190, 150, 255, 255))
        } else {
            current_style
                .with_background(Color::rgba(48, 36, 67, 255))
                .with_opacity(145)
                .with_border(1, 10, Color::rgba(130, 160, 210, 190))
        };

        ui.tree
            .element_mut(button_id)
            .map_err(|_| Status::ABORTED)?
            .set_style(style);
    }

    Ok(())
}

fn set_footer_text(ui: &mut BootUi, text: &str) -> Result<(), Status> {
    let footer = ui
        .tree
        .element_mut(ui.footer)
        .map_err(|_| Status::ABORTED)?;

    footer.set_text(text).map_err(|_| Status::ABORTED)?;

    Ok(())
}

fn render_ui(
    renderer: &mut Renderer<'_, '_>,
    ui: &BootUi,
    layout: &LayoutResult<UI_CAPACITY>,
) -> Result<(), PaintError> {
    renderer.clear(BACKGROUND_COLOR);

    paint(renderer, &ui.tree, layout)
}

fn render_dirty_region(
    renderer: &mut Renderer<'_, '_>,
    ui: &BootUi,
    layout: &LayoutResult<UI_CAPACITY>,
    rect: Rect,
) -> Result<(), Status> {
    paint_region(renderer, &ui.tree, layout, rect, BACKGROUND_COLOR).map_err(|_| Status::ABORTED)
}

fn update_footer_text(ui: &mut BootUi, text: &str) -> Result<bool, Status> {
    let unchanged = ui
        .tree
        .element(ui.footer)
        .map_err(|_| Status::ABORTED)?
        .text()
        == text;

    if unchanged {
        return Ok(false);
    }

    ui.tree
        .element_mut(ui.footer)
        .map_err(|_| Status::ABORTED)?
        .set_text(text)
        .map_err(|_| Status::ABORTED)?;

    Ok(true)
}

struct NativeBootRequest {
    kernel_bytes: Vec<u8>,
    initrd_bytes: Vec<u8>,
    command_line: String,
}

fn load_native_boot_request(
    storage: &mut StorageManager,
    target: &LinuxNativeTarget,
) -> Result<NativeBootRequest, String> {
    const MAX_KERNEL_SIZE: usize = 128 * 1024 * 1024;
    const MAX_INITRD_SIZE: usize = 512 * 1024 * 1024;

    let kernel_path = target.kernel_path().as_str();

    crate::boot::x86_64::serial::write_line(format_args!(
        "[NATIVE]: Reading kernel: {}",
        kernel_path,
    ));

    let kernel_bytes = read_unique_storage_file(storage, kernel_path, MAX_KERNEL_SIZE, "Kernel")?;

    crate::boot::x86_64::serial::write_line(format_args!(
        "[NATIVE]: Kernel loaded: {} bytes",
        kernel_bytes.len(),
    ));

    crate::boot::x86_64::serial::write_line(format_args!("[NATIVE]: Reading initrd...",));

    let initrd_bytes = read_initrd_bundle(storage, target, MAX_INITRD_SIZE)?;

    crate::boot::x86_64::serial::write_line(format_args!(
        "[NATIVE]: Initrd loaded: {} bytes",
        initrd_bytes.len(),
    ));

    Ok(NativeBootRequest {
        kernel_bytes,
        initrd_bytes,
        command_line: String::from(target.command_line()),
    })
}

fn read_unique_storage_file(
    storage: &mut StorageManager,
    path: &str,
    max_size: usize,
    label: &str,
) -> Result<Vec<u8>, String> {
    let mut matching_volume = None;
    let mut scan_error = None;

    for (index, volume) in storage.volumes_mut().iter_mut().enumerate() {
        match volume.metadata(path) {
            Ok(metadata) => {
                if metadata.is_directory() {
                    continue;
                }

                if metadata.size() == 0 {
                    return Err(format!("{} image is empty.", label));
                }

                if metadata.size() > max_size as u64 {
                    return Err(format!("{} image is too large.", label));
                }

                if matching_volume.is_some() {
                    return Err(format!("{} path is ambiguous.", label));
                }

                matching_volume = Some(index);
            }

            Err(error) if error.status() == Status::NOT_FOUND => {}

            Err(error) => {
                scan_error.get_or_insert(error.status());
            }
        }
    }

    if let Some(status) = scan_error {
        return Err(format!("{} discovery failed: {:?}", label, status,));
    }

    let Some(volume_index) = matching_volume else {
        return Err(format!("{} not found: {}", label, path));
    };

    let Some(volume) = storage.volume_mut(volume_index) else {
        return Err(String::from("Invalid storage volume."));
    };

    volume
        .read_file(path, max_size)
        .map_err(|error| format!("{} read failed: {:?}", label, error.status()))
}

fn read_initrd_bundle(
    storage: &mut StorageManager,
    target: &LinuxNativeTarget,
    max_total_size: usize,
) -> Result<Vec<u8>, String> {
    let mut result = Vec::new();

    for path in target.initrd_paths() {
        let part = read_unique_storage_file(storage, path.as_str(), max_total_size, "Initrd")?;

        let new_size = result
            .len()
            .checked_add(part.len())
            .ok_or_else(|| String::from("Initrd size overflow."))?;

        if new_size > max_total_size {
            return Err(String::from("Combined initrd is too large."));
        }

        result
            .try_reserve(part.len())
            .map_err(|_| String::from("Not enough memory for initrd buffer."))?;

        result.extend_from_slice(&part);
    }

    Ok(result)
}

struct NativeBootPreparation {
    kernel: KernelPlacement,
    initrd: Option<InitrdPlacement>,
    boot_params: BootParams,
}

struct PreparedNativeLinuxHandoff {
    boot_params: BootParams,

    zero_page: UefiPageBuffer,
    _kernel_pages: UefiPageBuffer,
    _initrd_pages: Option<UefiPageBuffer>,
    _command_line_pages: UefiPageBuffer,
    _stack_pages: UefiPageBuffer,
    _e820_ext_pages: UefiPageBuffer,

    _page_table_memory: UefiPageTableMemory,

    acpi_rsdp_mapping: Option<(PhysicalAddress, u64)>,
    trampoline_mapping: (PhysicalAddress, u64),

    cr3: PhysicalAddress,
    entry_point: PhysicalAddress,
    stack_top: u64,
}

fn __sios_uefi_efi_soft_reserve_enabled(command_line: &str) -> bool {
    for argument in command_line.split_ascii_whitespace() {
        let Some(options) = argument.strip_prefix("efi=") else {
            continue;
        };

        if options.split(',').any(|option| option == "nosoftreserve") {
            return false;
        }
    }

    true
}

fn __sios_x86_64_prepare_native_boot_params(
    kernel_bytes: &[u8],
    initrd_bytes: &[u8],
    header: &SetupHeader,
    command_line_address: PhysicalAddress,
    acpi_rsdp_address: Option<PhysicalAddress>,
    allocator: &mut PhysicalPageAllocator,
) -> Result<NativeBootPreparation, String> {
    let kernel = KernelPlacement::allocate(kernel_bytes, header, allocator)
        .map_err(|error| format!("Kernel placement failed: {:?}", error))?;

    let initrd = if initrd_bytes.is_empty() {
        None
    } else {
        Some(
            InitrdPlacement::allocate(initrd_bytes, header, allocator)
                .map_err(|error| format!("Initrd placement failed: {:?}", error))?,
        )
    };

    let mut builder = BootParamsBuilder::new(kernel_bytes, header)
        .map_err(|error| format!("Boot Params initialization failed: {:?}", error))?;

    builder
        .set_kernel_placement(kernel.load_address(), kernel.alignment() as u32)
        .map_err(|error| format!("Kernel Boot Params failed: {:?}", error))?;

    builder
        .set_command_line_address(command_line_address)
        .map_err(|error| format!("Command line Boot Params failed: {:?}", error))?;

    builder.set_acpi_rsdp_address(acpi_rsdp_address);

    match initrd.as_ref() {
        Some(initrd) => {
            builder
                .set_initrd(initrd.address(), initrd.image_size() as u64)
                .map_err(|error| format!("Initrd Boot Params failed: {:?}", error))?;
        }

        None => {
            builder
                .set_initrd(PhysicalAddress::NULL, 0)
                .map_err(|error| format!("Empty initrd setup failed: {:?}", error))?;
        }
    }

    let boot_params = builder.build();

    if boot_params.sentinel() != 0 || boot_params.boot_signature() != 0xAA55 {
        return Err(String::from("Boot Params validation failed."));
    }

    if boot_params.command_line_address() != command_line_address {
        return Err(String::from("Command line Boot Params mismatch."));
    }

    if let Some(initrd) = initrd.as_ref() {
        if boot_params.initrd_address() != initrd.address()
            || boot_params.initrd_size() != initrd.image_size() as u64
        {
            return Err(String::from("Initrd Boot Params mismatch."));
        }
    }

    Ok(NativeBootPreparation {
        kernel,
        initrd,
        boot_params,
    })
}

fn __sios_x86_64_range_covered_by_uefi_map(
    memory_map: &UefiMemoryMapSnapshot,
    start: u64,
    length: u64,
) -> bool {
    memory_map.covers_range(start, length)
}

fn __sios_x86_64_map_identity_range_and_verify(
    builder: &mut PageTableBuilder,
    storage: &mut UefiPageTableMemory,
    label: &str,
    start: PhysicalAddress,
    length: u64,
    flags: PageTableFlags,
) -> Result<(), String> {
    if length == 0 || start.as_u64() % PAGE_SIZE != 0 || length % PAGE_SIZE != 0 {
        return Err(format!("{} range is empty or unaligned.", label,));
    }

    let end = start
        .as_u64()
        .checked_add(length)
        .ok_or_else(|| format!("{} range overflow.", label))?;

    let mut offset = 0u64;

    while offset < length {
        let virtual_address = start
            .as_u64()
            .checked_add(offset)
            .ok_or_else(|| format!("{} address overflow.", label))?;

        match builder
            .translate(storage, virtual_address)
            .map_err(|error| {
                format!(
                    "{} translation failed at {:#x}: {:?}",
                    label, virtual_address, error,
                )
            })? {
            Some(translation) => {
                if translation.physical_address().as_u64() != virtual_address {
                    return Err(format!(
                        "{} has conflicting mapping at {:#x}.",
                        label, virtual_address,
                    ));
                }

                if !translation.flags().contains(flags) {
                    return Err(format!(
                        "{} has incompatible page flags at {:#x}.",
                        label, virtual_address,
                    ));
                }
            }

            None => {
                builder
                    .map_page(
                        storage,
                        virtual_address,
                        PhysicalAddress::new(virtual_address),
                        flags,
                    )
                    .map_err(|error| {
                        format!(
                            "{} mapping failed at {:#x}: {:?}",
                            label, virtual_address, error,
                        )
                    })?;

                let translation = builder
                    .translate(storage, virtual_address)
                    .map_err(|error| {
                        format!(
                            "{} verification failed at {:#x}: {:?}",
                            label, virtual_address, error,
                        )
                    })?
                    .ok_or_else(|| {
                        format!("{} mapping missing at {:#x}.", label, virtual_address,)
                    })?;

                if translation.physical_address().as_u64() != virtual_address {
                    return Err(format!(
                        "{} identity mapping mismatch at {:#x}.",
                        label, virtual_address,
                    ));
                }

                if !translation.flags().contains(flags) {
                    return Err(format!(
                        "{} mapped with incorrect flags at {:#x}.",
                        label, virtual_address,
                    ));
                }
            }
        }

        offset += PAGE_SIZE;
    }

    if start.as_u64() >= end {
        return Err(format!("{} has invalid range.", label));
    }

    Ok(())
}

fn __sios_x86_64_prepare_native_linux_handoff(
    request: NativeBootRequest,
) -> Result<PreparedNativeLinuxHandoff, String> {
    const MAX_MEMORY_DESCRIPTORS: usize = FINAL_MAP_CAPACITY;
    const MAX_PHYSICAL_ALLOCATIONS: usize = 8;
    const MAX_PAGE_TABLE_FRAMES: usize = 2048;

    const TRANSITION_STACK_PAGES: u64 = 4;
    const FOUR_GIB: u64 = 1u64 << 32;

    const CR4_PAE: u64 = 1 << 5;
    const CR4_LA57: u64 = 1 << 12;

    const LEGACY_LOW_MEMORY_END: u64 = 0xA0000;

    let NativeBootRequest {
        kernel_bytes,
        initrd_bytes,
        command_line: command_line_value,
    } = request;

    let image = LinuxKernelImage::parse(&kernel_bytes)
        .map_err(|error| format!("Kernel parse failed: {:?}", error))?;

    image
        .validate_native_x86_64()
        .map_err(|error| format!("Unsupported Linux kernel: {:?}", error))?;

    let header = image.header();

    let command_line = KernelCommandLine::new(&command_line_value, header)
        .map_err(|error| format!("Command line validation failed: {:?}", error))?;

    let mut memory_regions: Vec<MemoryRegion> = Vec::new();

    memory_regions
        .try_reserve_exact(MAX_MEMORY_DESCRIPTORS)
        .map_err(|_| String::from("Cannot reserve allocator memory map buffer."))?;

    let mut uefi_memory_map = UefiMemoryMapSnapshot::with_capacity(MAX_MEMORY_DESCRIPTORS)
        .map_err(|error| format!("Cannot reserve UEFI memory map: {:?}", error))?;

    let mut allocator =
        PhysicalPageAllocator::with_capacity(MAX_MEMORY_DESCRIPTORS, MAX_PHYSICAL_ALLOCATIONS)
            .map_err(|error| format!("Physical allocator init failed: {:?}", error))?;

    let memory_map = boot::memory_map(boot::MemoryType::LOADER_DATA)
        .map_err(|error| format!("UEFI memory map failed: {:?}", error.status()))?;

    let descriptor_count = memory_map.len();

    if descriptor_count > MAX_MEMORY_DESCRIPTORS {
        return Err(format!(
            "UEFI memory map has too many descriptors: {}",
            descriptor_count,
        ));
    }

    uefi_memory_map
        .capture(memory_map.entries())
        .map_err(|error| format!("UEFI memory map validation failed: {:?}", error))?;

    drop(memory_map);

    uefi_memory_map
        .write_allocator_regions(&mut memory_regions)
        .map_err(|error| format!("Allocator memory map construction failed: {:?}", error))?;

    allocator
        .initialize_from_regions(&mut memory_regions)
        .map_err(|error| format!("Physical memory map rejected: {:?}", error))?;

    let command_line_bytes = command_line.as_bytes_with_nul();

    let command_line_length = u64::try_from(command_line_bytes.len())
        .map_err(|_| String::from("Command line length overflow."))?;

    let command_line_pages = command_line_length
        .checked_add(PAGE_SIZE - 1)
        .ok_or_else(|| String::from("Command line page count overflow."))?
        / PAGE_SIZE;

    let command_line_max = if header.supports_above_4g() {
        None
    } else {
        Some(PhysicalAddress::new(FOUR_GIB))
    };

    let mut command_line_buffer = UefiPageBuffer::__sios_uefi_allocate_from_allocator(
        &mut allocator,
        command_line_pages.max(1),
        command_line_max,
    )
    .map_err(|error| format!("Command line page allocation failed: {:?}", error))?;

    command_line_buffer.as_mut_slice()[..command_line_bytes.len()]
        .copy_from_slice(command_line_bytes);

    let mut zero_page =
        UefiPageBuffer::__sios_uefi_allocate_from_allocator(&mut allocator, 1, None)
            .map_err(|error| format!("Zero Page allocation failed: {:?}", error))?;

    let stack_pages = UefiPageBuffer::__sios_uefi_allocate_from_allocator(
        &mut allocator,
        TRANSITION_STACK_PAGES,
        None,
    )
    .map_err(|error| format!("Transition stack allocation failed: {:?}", error))?;

    let e820_ext_pages = UefiPageBuffer::__sios_uefi_allocate_from_allocator(
        &mut allocator,
        E820_EXT_PAGE_COUNT,
        None,
    )
    .map_err(|error| format!("E820 extension allocation failed: {:?}", error,))?;

    let acpi_rsdp_info =
        match crate::boot::x86_64::uefi::__sios_uefi_find_acpi_rsdp(&uefi_memory_map) {
            Ok(info) => info,

            Err(error) => {
                crate::boot::x86_64::serial::write_line(format_args!(
                    "[ACPI][WARN] Invalid RSDP ignored: {:?}",
                    error,
                ));

                None
            }
        };

    let acpi_rsdp_address = acpi_rsdp_info.map(|info| info.address());

    let prepared = __sios_x86_64_prepare_native_boot_params(
        &kernel_bytes,
        &initrd_bytes,
        header,
        command_line_buffer.physical_address(),
        acpi_rsdp_address,
        &mut allocator,
    )?;

    let NativeBootPreparation {
        kernel,
        initrd,
        boot_params,
    } = prepared;

    let mut kernel_pages =
        UefiPageBuffer::__sios_uefi_allocate_at(kernel.load_address(), kernel.page_count())
            .map_err(|error| format!("UEFI kernel page allocation failed: {:?}", error))?;

    let mut initrd_pages = match initrd.as_ref() {
        Some(initrd) => Some(
            UefiPageBuffer::__sios_uefi_allocate_at(initrd.address(), initrd.page_count())
                .map_err(|error| format!("UEFI initrd page allocation failed: {:?}", error))?,
        ),

        None => None,
    };

    kernel
        .copy_into(&kernel_bytes, kernel_pages.as_mut_slice())
        .map_err(|error| format!("Kernel physical copy failed: {:?}", error))?;

    if let (Some(initrd_placement), Some(initrd_buffer)) = (initrd.as_ref(), initrd_pages.as_mut())
    {
        initrd_placement
            .copy_into(&initrd_bytes, initrd_buffer.as_mut_slice())
            .map_err(|error| format!("Initrd physical copy failed: {:?}", error))?;

        if initrd_placement.address() != initrd_buffer.physical_address() {
            return Err(String::from("Initrd physical allocation mismatch."));
        }
    }

    zero_page.as_mut_slice()[..BootParams::SIZE].copy_from_slice(boot_params.as_bytes());

    let paging_capabilities = PagingCapabilities::__sios_x86_64_detect_paging_capabilities()
        .map_err(|error| format!("CPU paging capability detection failed: {:?}", error))?;

    let cr4 = unsafe { crate::boot::x86_64::cpu::__sios_x86_64_read_cr4() };

    if cr4 & CR4_PAE == 0 {
        return Err(String::from("UEFI long mode is active without CR4.PAE."));
    }

    let paging_mode = if cr4 & CR4_LA57 != 0 {
        if !paging_capabilities.supports_five_level_paging() {
            return Err(String::from(
                "CR4.LA57 is active but CPU does not support LA57",
            ));
        }

        if !header.supports_five_level_paging() {
            return Err(String::from(
                "Linux kernel does not advertise enabled five-level paging support.",
            ));
        }

        PagingMode::FiveLevel
    } else {
        PagingMode::FourLevel
    };

    let mut page_table_memory = UefiPageTableMemory::with_capacity(MAX_PAGE_TABLE_FRAMES)
        .map_err(|error| format!("Page-table storage initialization failed: {:?}", error))?;

    let mut page_tables = PageTableBuilder::new(
        &mut page_table_memory,
        paging_mode,
        paging_capabilities.physical_address_bits(),
    )
    .map_err(|error| format!("Page-table root creation failed: {:?}", error))?;

    __sios_x86_64_map_identity_range_and_verify(
        &mut page_tables,
        &mut page_table_memory,
        "Linux legacy low memory (BDA + EBDA)",
        PhysicalAddress::new(0x0000),
        LEGACY_LOW_MEMORY_END,
        PageTableFlags::WRITABLE,
    )?;

    __sios_x86_64_map_identity_range_and_verify(
        &mut page_tables,
        &mut page_table_memory,
        "Linux kernel init_size",
        kernel.load_address(),
        kernel.allocation_size(),
        PageTableFlags::WRITABLE,
    )?;

    if let Some(initrd_buffer) = initrd_pages.as_ref() {
        __sios_x86_64_map_identity_range_and_verify(
            &mut page_tables,
            &mut page_table_memory,
            "Linux initrd",
            initrd_buffer.physical_address(),
            initrd_buffer.byte_len() as u64,
            PageTableFlags::WRITABLE,
        )?;
    }

    __sios_x86_64_map_identity_range_and_verify(
        &mut page_tables,
        &mut page_table_memory,
        "Linux Zero Page",
        zero_page.physical_address(),
        zero_page.byte_len() as u64,
        PageTableFlags::WRITABLE,
    )?;

    __sios_x86_64_map_identity_range_and_verify(
        &mut page_tables,
        &mut page_table_memory,
        "Linux command line",
        command_line_buffer.physical_address(),
        command_line_buffer.byte_len() as u64,
        PageTableFlags::WRITABLE,
    )?;

    __sios_x86_64_map_identity_range_and_verify(
        &mut page_tables,
        &mut page_table_memory,
        "Linux transition stack",
        stack_pages.physical_address(),
        stack_pages.byte_len() as u64,
        PageTableFlags::WRITABLE,
    )?;

    __sios_x86_64_map_identity_range_and_verify(
        &mut page_tables,
        &mut page_table_memory,
        "Linux E820 extension buffer",
        e820_ext_pages.physical_address(),
        e820_ext_pages.byte_len() as u64,
        PageTableFlags::WRITABLE,
    )?;

    let mut acpi_rsdp_mapping = None;

    if let Some(rsdp_info) = acpi_rsdp_info {
        let rsdp_address = rsdp_info.address().as_u64();
        let rsdp_length = rsdp_info.length();

        let page_offset = rsdp_address & (PAGE_SIZE - 1);

        let covered_length = page_offset
            .checked_add(rsdp_length)
            .ok_or_else(|| String::from("ACPI RSDP range overflow."))?;

        let mapped_length = covered_length
            .checked_add(PAGE_SIZE - 1)
            .ok_or_else(|| String::from("ACPI RSDP mapping size overflow."))?
            / PAGE_SIZE
            * PAGE_SIZE;

        let mapped_start = PhysicalAddress::new(rsdp_address & !(PAGE_SIZE - 1));

        if !uefi_memory_map.covers_range(mapped_start.as_u64(), mapped_length) {
            return Err(String::from(
                "ACPI RSDP is outside the captured UEFI memory map.",
            ));
        }

        __sios_x86_64_map_identity_range_and_verify(
            &mut page_tables,
            &mut page_table_memory,
            "ACPI RSDP",
            mapped_start,
            mapped_length,
            PageTableFlags::EMPTY,
        )?;

        acpi_rsdp_mapping = Some((mapped_start, mapped_length));
    }

    let (trampoline_start, trampoline_length) =
        crate::boot::x86_64::linux::handoff::__sios_x86_64_linux_handoff_region()
            .map_err(|error| format!("Linux trampoline range invalid: {:?}", error))?;

    if !__sios_x86_64_range_covered_by_uefi_map(
        &uefi_memory_map,
        trampoline_start.as_u64(),
        trampoline_length,
    ) {
        return Err(String::from(
            "Linux trampoline is not covered by the captured UEFI memory map.",
        ));
    }

    __sios_x86_64_map_identity_range_and_verify(
        &mut page_tables,
        &mut page_table_memory,
        "Linux handoff trampoline and GDT",
        trampoline_start,
        trampoline_length,
        PageTableFlags::EMPTY,
    )?;

    let trampoline_mapping = (trampoline_start, trampoline_length);

    let entry_point = kernel
        .entry_point()
        .map_err(|error| format!("Linux entry point calculation failed: {:?}", error))?;

    let kernel_end = kernel
        .load_address()
        .checked_add(kernel.allocation_size())
        .ok_or_else(|| String::from("Kernel mapping end overflow."))?;

    if entry_point.as_u64() < kernel.load_address().as_u64()
        || entry_point.as_u64() >= kernel_end.as_u64()
    {
        return Err(String::from(
            "Linux startup_64 entry point is outside the loaded kernel.",
        ));
    }

    let cr3 = page_tables.root_address();

    let stack_top = stack_pages
        .physical_address()
        .as_u64()
        .checked_add(stack_pages.byte_len() as u64)
        .ok_or_else(|| String::from("Transition stack top overflow."))?;

    if stack_top == 0 || stack_top % 16 != 0 {
        return Err(String::from("Transition stack is not 16-byte aligned."));
    }

    Ok(PreparedNativeLinuxHandoff {
        boot_params,
        zero_page,
        _kernel_pages: kernel_pages,
        _initrd_pages: initrd_pages,
        _command_line_pages: command_line_buffer,
        _stack_pages: stack_pages,
        _e820_ext_pages: e820_ext_pages,
        _page_table_memory: page_table_memory,
        acpi_rsdp_mapping,
        trampoline_mapping,
        cr3,
        entry_point,
        stack_top,
    })
}

fn __sios_x86_64_halt_after_exit_boot_services(args: core::fmt::Arguments<'_>) -> ! {
    crate::boot::x86_64::serial::write_line(args);

    unsafe {
        crate::boot::x86_64::cpu::__sios_x86_64_halt();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FinalMapValidationError {
    Kernel,
    Initrd,
    ZeroPage,
    CommandLine,
    TransitionStack,
    E820Extension,
    AcpiRsdp,
    Trampoline,
    PageTableFrame(usize),
}

fn __sios_x86_64_require_final_map_range(
    memory_map: &UefiMemoryMapSnapshot,
    start: PhysicalAddress,
    length: u64,
) -> bool {
    memory_map.covers_range(start.as_u64(), length)
}

fn __sios_x86_64_validate_final_handoff_map(
    memory_map: &UefiMemoryMapSnapshot,
    prepared: &PreparedNativeLinuxHandoff,
) -> Result<(), FinalMapValidationError> {
    if !__sios_x86_64_require_final_map_range(
        memory_map,
        prepared._kernel_pages.physical_address(),
        prepared._kernel_pages.byte_len() as u64,
    ) {
        return Err(FinalMapValidationError::Kernel);
    }

    if let Some(initrd) = prepared._initrd_pages.as_ref() {
        if !__sios_x86_64_require_final_map_range(
            memory_map,
            initrd.physical_address(),
            initrd.byte_len() as u64,
        ) {
            return Err(FinalMapValidationError::Initrd);
        }
    }

    if !__sios_x86_64_require_final_map_range(
        memory_map,
        prepared.zero_page.physical_address(),
        prepared.zero_page.byte_len() as u64,
    ) {
        return Err(FinalMapValidationError::ZeroPage);
    }

    if !__sios_x86_64_require_final_map_range(
        memory_map,
        prepared._command_line_pages.physical_address(),
        prepared._command_line_pages.byte_len() as u64,
    ) {
        return Err(FinalMapValidationError::CommandLine);
    }

    if !__sios_x86_64_require_final_map_range(
        memory_map,
        prepared._stack_pages.physical_address(),
        prepared._stack_pages.byte_len() as u64,
    ) {
        return Err(FinalMapValidationError::TransitionStack);
    }

    if !__sios_x86_64_require_final_map_range(
        memory_map,
        prepared._e820_ext_pages.physical_address(),
        prepared._e820_ext_pages.byte_len() as u64,
    ) {
        return Err(FinalMapValidationError::E820Extension);
    }

    if let Some((start, length)) = prepared.acpi_rsdp_mapping {
        if !memory_map.covers_range(start.as_u64(), length) {
            return Err(FinalMapValidationError::AcpiRsdp);
        }
    }

    let (trampoline_start, trampoline_length) = prepared.trampoline_mapping;

    if !memory_map.covers_range(trampoline_start.as_u64(), trampoline_length) {
        return Err(FinalMapValidationError::Trampoline);
    }

    for (index, frame) in prepared._page_table_memory.frame_addresses().enumerate() {
        if !memory_map.covers_range(frame.as_u64(), PAGE_SIZE) {
            return Err(FinalMapValidationError::PageTableFrame(index));
        }
    }

    Ok(())
}

fn __sios_x86_64_exit_boot_services_stage(request: NativeBootRequest) -> Status {
    const FINAL_MAP_CAPACITY: usize = 4096;

    let soft_reserve_enabled = __sios_uefi_efi_soft_reserve_enabled(&request.command_line);

    let mut final_memory_map = match UefiMemoryMapSnapshot::with_capacity(FINAL_MAP_CAPACITY) {
        Ok(snapshot) => snapshot,

        Err(error) => {
            report_error(
                &format!("Final UEFI memory-map reservation failed: {:?}", error,),
                Status::OUT_OF_RESOURCES,
            );

            return Status::OUT_OF_RESOURCES;
        }
    };

    let mut final_e820_map = match E820Map::with_capacity(FINAL_MAP_CAPACITY) {
        Ok(map) => map,

        Err(error) => {
            report_error(
                &format!("Final E820 reservation failed: {:?}", error),
                Status::OUT_OF_RESOURCES,
            );

            return Status::OUT_OF_RESOURCES;
        }
    };

    let mut prepared = match __sios_x86_64_prepare_native_linux_handoff(request) {
        Ok(prepared) => prepared,

        Err(error) => {
            report_error(&error, Status::ABORTED);
            return Status::ABORTED;
        }
    };

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] Native Linux handoff prepared"
    ));

    system::with_stdout(|stdout| {
        let _ = stdout.clear();

        let _ = writeln!(stdout, "SIOS Bootloader");
        let _ = writeln!(stdout);
        let _ = writeln!(stdout, "Native Linux handoff prepared.");
        let _ = writeln!(stdout, "Exiting UEFI Boot Services...");
    });

    crate::boot::x86_64::serial::write_line(format_args!("[HANDOFF] Calling ExitBootServices"));

    let final_map = unsafe { crate::boot::x86_64::uefi::__sios_uefi_exit_boot_services() };

    crate::boot::x86_64::serial::write_line(format_args!("[HANDOFF] ExitBootServices returned"));

    if let Err(error) = final_memory_map.capture(final_map.entries()) {
        __sios_x86_64_halt_after_exit_boot_services(format_args!(
            "[FATAL] Final memory map capture failed: {:?}",
            error,
        ));
    }

    if let Err(error) = __sios_x86_64_validate_final_handoff_map(&final_memory_map, &prepared) {
        __sios_x86_64_halt_after_exit_boot_services(format_args!(
            "[FATAL] Final handoff map validation failed: {:?}",
            error,
        ));
    }

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] Final physical ranges validated",
    ));

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] UEFI descriptors: {}",
        final_memory_map.len(),
    ));

    if let Err(error) = final_e820_map.build_from_uefi_map(&final_memory_map, soft_reserve_enabled)
    {
        __sios_x86_64_halt_after_exit_boot_services(format_args!(
            "[FATAL] E820 construction failed: {:?}",
            error,
        ));
    }

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] E820 entries: {}",
        final_e820_map.len(),
    ));

    if final_e820_map.is_empty() {
        __sios_x86_64_halt_after_exit_boot_services(format_args!(
            "[FATAL] Final E820 map is empty."
        ));
    }

    let e820_entries = final_e820_map.entries();

    let inline_count = e820_entries.len().min(E820_MAX_ENTRIES);

    let extended_entries = &e820_entries[inline_count..];

    if let Err(error) = prepared
        .boot_params
        .set_e820_entries(&e820_entries[..inline_count])
    {
        __sios_x86_64_halt_after_exit_boot_services(format_args!(
            "[FATAL] Writing inline E820 entries failed: {:?}",
            error,
        ));
    }

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] Inline E820 entries: {}",
        inline_count,
    ));

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] Extended E820 entries: {}",
        extended_entries.len(),
    ));

    if !extended_entries.is_empty() {
        let written = match __sios_linux_write_e820_extension(
            prepared._e820_ext_pages.as_mut_slice(),
            extended_entries,
        ) {
            Ok(size) => size,

            Err(error) => {
                __sios_x86_64_halt_after_exit_boot_services(format_args!(
                    "[FATAL] E820 extension serialization failed: {:?}",
                    error,
                ));
            }
        };

        if let Err(error) = prepared
            .boot_params
            .set_setup_data_address(prepared._e820_ext_pages.physical_address())
        {
            __sios_x86_64_halt_after_exit_boot_services(format_args!(
                "[FATAL] setup_data pointer setup failed: {:?}",
                error,
            ));
        }

        crate::boot::x86_64::serial::write_line(format_args!(
            "[HANDOFF] SETUP_E820_EXT at {:#018x}, {} bytes",
            prepared._e820_ext_pages.physical_address().as_u64(),
            written,
        ));
    } else {
        if let Err(error) = prepared
            .boot_params
            .set_setup_data_address(PhysicalAddress::NULL)
        {
            __sios_x86_64_halt_after_exit_boot_services(format_args!(
                "[FATAL] Clearing setup_data failed: {:?}",
                error,
            ));
        }
    }

    if let Err(error) = prepared.boot_params.validate_for_handoff() {
        __sios_x86_64_halt_after_exit_boot_services(format_args!(
            "[FATAL] boot_params validation failed: {:?}",
            error,
        ));
    }

    prepared.zero_page.as_mut_slice()[..BootParams::SIZE]
        .copy_from_slice(prepared.boot_params.as_bytes());

    let cr3 = prepared.cr3.as_u64();
    let entry_point = prepared.entry_point.as_u64();
    let boot_params = prepared.zero_page.physical_address().as_u64();
    let stack_top = prepared.stack_top;

    crate::boot::x86_64::serial::write_line(format_args!("[HANDOFF] CR3 = {:#018x}", cr3,));

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] Linux entry = {:#018x}",
        entry_point,
    ));

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] boot_params = {:#018x}",
        boot_params,
    ));

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] Stack top = {:#018x}",
        stack_top,
    ));

    core::mem::forget(final_map);
    core::mem::forget(final_memory_map);
    core::mem::forget(final_e820_map);
    core::mem::forget(prepared);

    crate::boot::x86_64::serial::write_line(format_args!(
        "[HANDOFF] Calling assembly Linux handoff"
    ));

    unsafe {
        crate::boot::x86_64::linux::handoff::__sios_x86_64_linux_handoff(
            cr3,
            entry_point,
            boot_params,
            stack_top,
        )
    }
}

fn handle_input_event(
    event: InputEvent,
    ui: &mut BootUi,
    renderer: &mut Renderer<'_, '_>,
    layout: &LayoutResult<UI_CAPACITY>,
) -> Result<Option<NativeBootRequest>, Status> {
    match event {
        InputEvent::Up | InputEvent::Down => {
            let old_index = ui.manager.selected_index();

            let old_rect = layout.rect(ui.buttons[old_index]).ok_or(Status::ABORTED)?;

            match event {
                InputEvent::Up => {
                    ui.manager.select_previous();
                }

                InputEvent::Down => {
                    ui.manager.select_next();
                }

                _ => {}
            }

            let new_index = ui.manager.selected_index();

            if new_index != old_index {
                apply_button_styles(ui)?;

                let new_rect = layout.rect(ui.buttons[new_index]).ok_or(Status::ABORTED)?;

                render_dirty_region(renderer, ui, layout, old_rect)?;

                render_dirty_region(renderer, ui, layout, new_rect)?;
            }

            if update_footer_text(ui, NAVIGATION_TEXT)? {
                let footer_rect = layout.rect(ui.footer).ok_or(Status::ABORTED)?;

                render_dirty_region(renderer, ui, layout, footer_rect)?;
            }
        }

        InputEvent::Confirm => {
            let selected_name = String::from(ui.manager.selected_entry().name());

            let selected_target = ui.manager.selected_entry().target().clone();

            let message = match selected_target {
                BootTarget::LinuxNative(target) => {
                    match load_native_boot_request(&mut ui._storage, &target) {
                        Ok(request) => {
                            update_footer_text(
                                ui,
                                "NATIVE LINUX SELECTED - EXITING UEFI BOOT SERVICES",
                            )?;

                            render_ui(renderer, ui, layout).map_err(|_| Status::ABORTED)?;

                            return Ok(Some(request));
                        }

                        Err(error) => error,
                    }
                }

                BootTarget::LinuxEfiStub(target) | BootTarget::EfiChainload(target) => {
                    clear_text_console();

                    renderer.clear(Color::rgb(0, 0, 0));

                    let result = crate::boot::efi::chainload(&mut ui._storage, &target);

                    clear_text_console();

                    match result {
                        Ok(()) => {
                            format!("{} returned to SIOS.", selected_name,)
                        }

                        Err(error) => {
                            format!(
                                "EFI chainload failed: {:?} ({:?})",
                                error.stage(),
                                error.status(),
                            )
                        }
                    }
                }
            };

            update_footer_text(ui, &message)?;

            render_ui(renderer, ui, layout).map_err(|_| Status::ABORTED)?;
        }

        InputEvent::Cancel => {
            if update_footer_text(ui, NAVIGATION_TEXT)? {
                let footer_rect = layout.rect(ui.footer).ok_or(Status::ABORTED)?;

                render_dirty_region(renderer, ui, layout, footer_rect)?;
            }
        }
    }

    Ok(None)
}

#[derive(Debug)]
enum InputLoopFailure {
    Keyboard(Status),
    Ui { event: InputEvent, status: Status },
}

fn run_input_loop(
    input: &mut Input,
    ui: &mut BootUi,
    renderer: &mut Renderer<'_, '_>,
    layout: &LayoutResult<UI_CAPACITY>,
) -> Result<NativeBootRequest, InputLoopFailure> {
    loop {
        match read_event(input) {
            Ok(Some(event)) => match handle_input_event(event, ui, renderer, layout) {
                Ok(Some(request)) => return Ok(request),

                Ok(None) => {}

                Err(status) => {
                    return Err(InputLoopFailure::Ui { event, status });
                }
            },

            Ok(None) => {
                boot::stall(30_000);
            }

            Err(error) => {
                return Err(InputLoopFailure::Keyboard(error.status()));
            }
        }
    }
}

pub fn run() -> Status {
    crate::boot::x86_64::serial::init();

    crate::boot::x86_64::serial::write_line(format_args!("[SIOS] Bootloader runtime entered"));

    if let Err(error) = helpers::init() {
        return error.status();
    }

    let boot_manager = match BootConfig::development().and_then(BootManager::new) {
        Ok(manager) => manager,

        Err(_) => {
            let status = Status::ABORTED;

            report_error("Failed to initialize boot catalog.", status);

            return status;
        }
    };

    let storage = match StorageManager::discover() {
        Ok(storage) => storage,

        Err(error) => {
            let status = error.status();

            report_error("Failed to initialize UEFI storage.", status);

            return status;
        }
    };

    let mut gop = match firmware::open_graphics_output() {
        Ok(gop) => gop,

        Err(error) => {
            let status = error.status();

            report_error("Failed to open Graphics Output Protocol.", status);

            return status;
        }
    };

    let mut framebuffer = match FrameBuffer::new(&mut gop) {
        Ok(framebuffer) => framebuffer,

        Err(error) => {
            let status = error.status();

            report_error("Failed to initialize framebuffer.", status);

            return status;
        }
    };

    let width = framebuffer.width().min(i32::MAX as usize) as u32;

    let height = framebuffer.height().min(i32::MAX as usize) as u32;

    let margin_x = width / 8;
    let margin_y = height / 6;

    let panel_width = width.saturating_sub(margin_x.saturating_mul(2));

    let panel_height = height.saturating_sub(margin_y.saturating_mul(2));

    let viewport = Rect::new(margin_x as i32, margin_y as i32, panel_width, panel_height);

    let ui = match build_boot_ui(boot_manager, storage) {
        Some(ui) => ui,

        None => {
            let status = Status::OUT_OF_RESOURCES;

            report_error("Failed to construct UI.", status);

            return status;
        }
    };

    let layout = match LayoutEngine::compute(&ui.tree, viewport) {
        Ok(layout) => layout,

        Err(_) => {
            let status = Status::ABORTED;

            report_error("Failed to calculate UI layout.", status);

            return status;
        }
    };

    let mut renderer = Renderer::new(&mut framebuffer);

    if render_ui(&mut renderer, &ui, &layout).is_err() {
        drop(renderer);

        let status = Status::ABORTED;

        report_error("Failed to render initial UI.", status);

        return status;
    }

    let runtime_state = RefCell::new((ui, renderer));

    let input_status = system::with_stdin(|stdin| {
        let mut state = runtime_state.borrow_mut();

        let (ui, renderer) = &mut *state;

        run_input_loop(stdin, ui, renderer, &layout)
    });

    drop(runtime_state);

    drop(layout);
    drop(framebuffer);
    drop(gop);

    match input_status {
        Ok(request) => __sios_x86_64_exit_boot_services_stage(request),

        Err(InputLoopFailure::Keyboard(status)) => {
            report_error("UEFI Keyboard protocol failed.", status);

            status
        }

        Err(InputLoopFailure::Ui { event, status }) => {
            let message = format!("Boot UI failed while handling: {:?}", event,);

            report_error(&message, status);

            status
        }
    }
}
