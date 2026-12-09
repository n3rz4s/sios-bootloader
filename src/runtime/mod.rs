use alloc::{format, string::String, vec::Vec};

use core::{cell::RefCell, fmt::Write, ptr::NonNull};

use uefi::{Status, boot, helpers, proto::console::text::Input, system};

use uefi::mem::memory_map::MemoryMap;

use crate::{
    boot::{
        BootConfig, BootManager, BootParams, BootParamsBuilder, BootTarget, E820Entry, E820Map,
        InitrdPlacement, KernelCommandLine, KernelPlacement, LinuxKernelImage, LinuxNativeTarget,
        MemoryRegion, PAGE_SIZE, PageTableBuilder, PageTableError, PageTableFlags,
        PageTableStorage, PagingCapabilities, PagingMode, PhysicalAddress, PhysicalPageAllocator,
        SetupHeader, StorageManager, UefiMemoryMapSnapshot, UefiPageTableMemory,
    },
    firmware,
    graphics::{Color, FrameBuffer, Rect, Renderer},
    input::{InputEvent, read_event},
    ui::{
        Button, Dimension, ElementId, Label, LayoutEngine, LayoutResult, List, PaintError, Panel,
        UiTree, paint, paint_region,
    },
};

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

    let kernel_bytes = read_unique_storage_file(
        storage,
        kernel_path,
        MAX_KERNEL_SIZE,
        "Kernel",
    )?;

    let initrd_bytes = read_initrd_bundle(
        storage,
        target,
        MAX_INITRD_SIZE,
    )?;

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
    command_line_size: usize,
}

fn efi_soft_reserve_enabled(command_line: &KernelCommandLine) -> bool {
    for argument in command_line
        .as_bytes()
        .split(|byte| *byte == b' ' || *byte == b'\t')
    {
        let Some(options) = argument.strip_prefix(b"efi=") else {
            continue;
        };

        if options
            .split(|byte| *byte == b',')
            .any(|option| option == b"nosoftreserve")
        {
            return false;
        }
    }

    true
}

fn efi_soft_reserve_enabled_from_str(
    command_line: &str,
) -> bool {
    for argument in command_line.split_ascii_whitespace() {
        let Some(options) = argument.strip_prefix("efi=") else {
            continue;
        };

        if options
            .split(',')
            .any(|option| option == "nosoftreserve")
        {
            return false;
        }
    }
    
    true
}

fn __sios_x86_64_exit_boot_services_stage(
    request: NativeBootRequest,
) -> Status {
    const FINAL_MAP_CAPACITY: usize = 4096;

    let soft_reserve_enabled = 
        efi_soft_reserve_enabled_from_str(
            &request.command_line,
        );

    let mut final_memory_map = match UefiMemoryMapSnapshot::with_capacity(
        FINAL_MAP_CAPACITY,
    ) {
        Ok(snapshot) => snapshot,

        Err(error) => {
            report_error(
                &format!(
                    "Final EFI memory map reservation failed: {:?}",
                    error,
                ),
                Status::OUT_OF_RESOURCES,
            );

            return Status::OUT_OF_RESOURCES;
        }
    };

    let mut final_e820_map = match E820Map::with_capacity(
        FINAL_MAP_CAPACITY,
    ) {
        Ok(map) => map,

        Err(error) => {
            report_error(
                &format!(
                    "Final E820 buffer reservation failed: {:?}",
                    error,
                ),
                Status::OUT_OF_RESOURCES,
            );

            return Status::OUT_OF_RESOURCES;
        }
    };

    let stage_result = stage_native_kernel_in_uefi_memory(
        &request.kernel_bytes,
        &request.initrd_bytes,
        &request.command_line,
    );

    if !stage_result.starts_with("PHYS STAGE OK") {
        report_error(
            &stage_result,
            Status::ABORTED,
        );

        return Status::ABORTED;
    }

    drop(stage_result);
    drop(request);

    report_error(
        "SIOS: Native stage validated. Exiting UEFI Boot Services.",
        Status::SUCCESS,
    );

    let final_map = unsafe {
        crate::boot::x86_64::uefi::__sios_uefi_exit_boot_services()
    };

    if final_memory_map
        .capture(final_map.entries())
        .is_err()
    {
        unsafe {
            crate::boot::x86_64::cpu::__sios_x86_64_halt();
        }
    }

    if final_e820_map
        .build_from_uefi_map(
            &final_memory_map,
            soft_reserve_enabled,
        )
        .is_err()
    {
        unsafe {
            crate::boot::x86_64::cpu::__sios_x86_64_halt();
        }
    }

    if final_e820_map.is_empty()
        || final_e820_map.len() > 128
    {
        unsafe {
            crate::boot::x86_64::cpu::__sios_x86_64_halt();
        }
    }

    core::mem::forget(final_map);
    core::mem::forget(final_memory_map);
    core::mem::forget(final_e820_map);

    unsafe {
        crate::boot::x86_64::cpu::__sios_x86_64_halt();
    }
}

fn prepare_native_boot(
    kernel_bytes: &[u8],
    initrd_bytes: &[u8],
    header: &SetupHeader,
    command_line: &KernelCommandLine,
    e820_entries: &[E820Entry],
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

    builder
        .set_e820_entries(e820_entries)
        .map_err(|error| format!("E820 Boot Params failed: {:?}", error,))?;

    let boot_params = builder.build();

    if boot_params.sentinel() != 0 || boot_params.boot_signature() != 0xAA55 {
        return Err(String::from("Boot Params validation failed."));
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
        command_line_size: command_line.len(),
    })
}

struct UefiPageBuffer {
    pointer: NonNull<u8>,
    page_count: usize,
    byte_len: usize,
}

impl UefiPageBuffer {
    fn allocate_at(address: PhysicalAddress, page_count: u64) -> Result<Self, Status> {
        let page_count = usize::try_from(page_count).map_err(|_| Status::OUT_OF_RESOURCES)?;

        let byte_len = page_count
            .checked_mul(PAGE_SIZE as usize)
            .ok_or(Status::OUT_OF_RESOURCES)?;

        let pointer = boot::allocate_pages(
            boot::AllocateType::Address(address.as_u64()),
            boot::MemoryType::LOADER_DATA,
            page_count,
        )
        .map_err(|error| error.status())?;

        if pointer.as_ptr() as u64 != address.as_u64() {
            let _ = unsafe { boot::free_pages(pointer, page_count) };

            return Err(Status::ABORTED);
        }

        Ok(Self {
            pointer,
            page_count,
            byte_len,
        })
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.pointer.as_ptr(), self.byte_len) }
    }
}

impl Drop for UefiPageBuffer {
    fn drop(&mut self) {
        let _ = unsafe { boot::free_pages(self.pointer, self.page_count) };
    }
}

fn map_identity_range_and_verify<S: PageTableStorage>(
    builder: &mut PageTableBuilder,
    storage: &mut S,
    label: &str,
    start: PhysicalAddress,
    length: u64,
) -> Result<(), String> {
    if length == 0 {
        return Err(format!("{} range is empty.", label));
    }

    builder
        .map_identity_range(storage, start, length, PageTableFlags::WRITABLE)
        .map_err(|error| format!("{} mapping failed: {:?}", label, error,))?;

    let last_offset = length
        .checked_sub(1)
        .ok_or_else(|| format!("{} range is empty.", label))?;

    let last = start
        .checked_add(last_offset)
        .ok_or_else(|| format!("{} range overflow.", label))?;

    let middle = start
        .checked_add(length / 2)
        .ok_or_else(|| format!("{} midpoint overflow.", label))?;

    let addresses = [start.as_u64(), middle.as_u64(), last.as_u64()];

    for virtual_address in addresses {
        let translation = builder
            .translate(storage, virtual_address)
            .map_err(|error| {
                format!(
                    "{} translation failed at {:#x}: {:?}",
                    label, virtual_address, error,
                )
            })?
            .ok_or_else(|| format!("{} mapping missing at {:#x}.", label, virtual_address,))?;

        let expected = PhysicalAddress::new(virtual_address);

        if translation.physical_address() != expected {
            return Err(format!(
                "{} translation mismatch at {:#x}: expected {:#x}, got {:#x}.",
                label,
                virtual_address,
                expected.as_u64(),
                translation.physical_address().as_u64(),
            ));
        }
    }

    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct NativePageTableProbe {
    pml4_tables: usize,
    pml5_tables: usize,
    total_tables: usize,
}

fn build_native_page_table_probe(
    storage: &mut UefiPageTableMemory,
    kernel: &KernelPlacement,
    initrd: Option<&InitrdPlacement>,
    physical_address_bits: u8,
) -> Result<NativePageTableProbe, String> {
    const PML5_ONLY_ALIAS: u64 = 0x00F0_0000_0000_0000;

    let mut pml4 = PageTableBuilder::new(storage, PagingMode::FourLevel, physical_address_bits)
        .map_err(|error| format!("PML4 initialization failed: {:?}", error,))?;

    map_identity_range_and_verify(
        &mut pml4,
        storage,
        "PML4 kernel",
        kernel.load_address(),
        kernel.allocation_size(),
    )?;

    if let Some(initrd) = initrd {
        map_identity_range_and_verify(
            &mut pml4,
            storage,
            "PML4 initrd",
            initrd.address(),
            initrd.allocation_size(),
        )?;
    }

    match pml4.translate(storage, PML5_ONLY_ALIAS) {
        Err(PageTableError::InvalidVirtualAddress) => {}

        Ok(_) => {
            return Err(String::from(
                "PML4 accepted a non-canonical 48-bit address.",
            ));
        }

        Err(error) => {
            return Err(format!("PML4 canonical-address check failed: {:?}", error,));
        }
    }

    let pml4_tables = pml4.table_count();

    let mut pml5 = PageTableBuilder::new(storage, PagingMode::FiveLevel, physical_address_bits)
        .map_err(|error| format!("PML5 initialization failed: {:?}", error,))?;

    map_identity_range_and_verify(
        &mut pml5,
        storage,
        "PML5 kernel",
        kernel.load_address(),
        kernel.allocation_size(),
    )?;

    if let Some(initrd) = initrd {
        map_identity_range_and_verify(
            &mut pml5,
            storage,
            "PML5 initrd",
            initrd.address(),
            initrd.allocation_size(),
        )?;
    }

    pml5.map_page(
        storage,
        PML5_ONLY_ALIAS,
        kernel.load_address(),
        PageTableFlags::WRITABLE,
    )
    .map_err(|error| format!("PML5 high mapping failed: {:?}", error,))?;

    let alias_translation = pml5
        .translate(storage, PML5_ONLY_ALIAS)
        .map_err(|error| format!("PML5 high translation failed: {:?}", error,))?
        .ok_or_else(|| String::from("PML5 high mapping was not found."))?;

    if alias_translation.physical_address() != kernel.load_address() {
        return Err(String::from(
            "PML5 high mapping translated to an incorrect physical address.",
        ));
    }

    let pml5_tables = pml5.table_count();

    Ok(NativePageTableProbe {
        pml4_tables,
        pml5_tables,
        total_tables: storage.allocated_table_count(),
    })
}

fn stage_native_kernel_in_uefi_memory(
    kernel_bytes: &[u8],
    initrd_bytes: &[u8],
    command_line_value: &str,
) -> String {
    const MAX_MEMORY_DESCRIPTORS: usize = 1024;
    const MAX_PHYSICAL_ALLOCATORS: usize = 2;
    const MAX_PAGE_TABLE_FRAMES: usize = 2048;

    let image = match LinuxKernelImage::parse(kernel_bytes) {
        Ok(image) => image,
        Err(error) => {
            return format!("Kernel parse failed: {:?}", error,);
        }
    };

    if let Err(error) = image.validate_native_x86_64() {
        return format!("Unsupported Linux kernel: {:?}", error,);
    }

    let header = image.header();

    let command_line = match KernelCommandLine::new(command_line_value, header) {
        Ok(command_line) => command_line,
        Err(error) => {
            return format!("Command line validation failed: {:?}", error,);
        }
    };

    let mut memory_regions: Vec<MemoryRegion> = Vec::new();

    if memory_regions
        .try_reserve_exact(MAX_MEMORY_DESCRIPTORS)
        .is_err()
    {
        return String::from("Cannot reserve allocator memory map buffer.");
    }

    let mut uefi_memory_map = match UefiMemoryMapSnapshot::with_capacity(MAX_MEMORY_DESCRIPTORS) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            return format!("Cannot reserve UEFI memory map snapshot: {:?}", error,);
        }
    };

    let mut e820_map = match E820Map::with_capacity(MAX_MEMORY_DESCRIPTORS) {
        Ok(map) => map,
        Err(error) => {
            return format!("Cannot reserve E820 map buffer: {:?}", error,);
        }
    };

    let mut allocator =
        match PhysicalPageAllocator::with_capacity(MAX_MEMORY_DESCRIPTORS, MAX_PHYSICAL_ALLOCATORS)
        {
            Ok(allocator) => allocator,
            Err(error) => {
                return format!("Physical allocator init failed: {:?}", error,);
            }
        };

    let paging_capabilities = match PagingCapabilities::detect() {
        Ok(capabilities) => capabilities,
        Err(error) => {
            return format!("CPU paging capabilities detection failed: {:?}", error,);
        }
    };

    let mut page_table_memory = match UefiPageTableMemory::with_capacity(MAX_PAGE_TABLE_FRAMES) {
        Ok(storage) => storage,
        Err(error) => {
            return format!("Page-table storage initialization failed: {:?}", error,);
        }
    };

    let memory_map = match boot::memory_map(boot::MemoryType::LOADER_DATA) {
        Ok(memory_map) => memory_map,
        Err(error) => {
            return format!("UEFI memory map failed: {:?}", error.status(),);
        }
    };

    let descriptor_count = memory_map.len();

    if descriptor_count > MAX_MEMORY_DESCRIPTORS {
        return format!(
            "UEFI memory map has too many descriptors: {}",
            descriptor_count,
        );
    }

    if let Err(error) = uefi_memory_map.capture(memory_map.entries()) {
        return format!("UEFI memory map validation failed: {:?}", error,);
    }

    drop(memory_map);

    let soft_reserve_enabled = efi_soft_reserve_enabled(&command_line);

    if let Err(error) = e820_map.build_from_uefi_map(&uefi_memory_map, soft_reserve_enabled) {
        return format!("Linux E820 map construction failed: {:?}", error,);
    }

    if let Err(error) = uefi_memory_map.write_allocator_regions(&mut memory_regions) {
        return format!("Allocator memory map construction failed: {:?}", error,);
    }

    if let Err(error) = allocator.initialize_from_regions(&mut memory_regions) {
        return format!("Physical memory map rejected: {:?}", error,);
    }

    let prepared = match prepare_native_boot(
        kernel_bytes,
        initrd_bytes,
        header,
        &command_line,
        e820_map.entries(),
        &mut allocator,
    ) {
        Ok(prepared) => prepared,
        Err(error) => return error,
    };

    let mut kernel_pages = match UefiPageBuffer::allocate_at(
        prepared.kernel.load_address(),
        prepared.kernel.page_count(),
    ) {
        Ok(pages) => pages,
        Err(status) => {
            return format!("UEFI kernel page allocation failed: {:?}", status,);
        }
    };

    let mut initrd_pages = match prepared.initrd.as_ref() {
        Some(initrd) => match UefiPageBuffer::allocate_at(initrd.address(), initrd.page_count()) {
            Ok(pages) => Some(pages),
            Err(status) => {
                return format!("UEFI initrd page allocation failed: {:?}", status,);
            }
        },
        None => None,
    };

    if let Err(error) = prepared
        .kernel
        .copy_into(kernel_bytes, kernel_pages.as_mut_slice())
    {
        return format!("Kernel physical copy failed: {:?}", error);
    }

    if let (Some(initrd), Some(pages)) = (prepared.initrd.as_ref(), initrd_pages.as_mut()) {
        if let Err(error) = initrd.copy_into(initrd_bytes, pages.as_mut_slice()) {
            return format!("Initrd physical copy failed: {:?}", error);
        }
    }

    let page_table_probe = match build_native_page_table_probe(
        &mut page_table_memory,
        &prepared.kernel,
        prepared.initrd.as_ref(),
        paging_capabilities.physical_address_bits(),
    ) {
        Ok(probe) => probe,
        Err(error) => {
            return format!("PML4/PML5 runtime validation failed: {:?}", error,);
        }
    };

    let kernel_address = prepared.kernel.load_address().as_u64();

    let initrd_address = prepared
        .initrd
        .as_ref()
        .map(|initrd| initrd.address().as_u64())
        .unwrap_or(0);

    let initrd_size = prepared
        .initrd
        .as_ref()
        .map(|initrd| initrd.image_size())
        .unwrap_or(0);

    let kernel_size = prepared.kernel.allocation_size();

    let physical_address_bits = paging_capabilities.physical_address_bits();

    let la57_supported = paging_capabilities.supports_five_level_paging();

    let pml4_tables = page_table_probe.pml4_tables;
    let pml5_tables = page_table_probe.pml5_tables;
    let total_tables = page_table_probe.total_tables;

    drop(page_table_memory);

    drop(initrd_pages);
    drop(kernel_pages);

    format!(
        "PHYS STAGE OK K={:#x} I={:#x} INITRD={}B KALLOC={}B MAP={} PML4=OK({}) PML5=OK({}) PT={} PA={} LA57={}",
        kernel_address,
        initrd_address,
        initrd_size,
        kernel_size,
        descriptor_count,
        pml4_tables,
        pml5_tables,
        total_tables,
        physical_address_bits,
        if la57_supported { "YES" } else { "NO" },
    )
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
                    match load_native_boot_request(
                        &mut ui._storage,
                        &target,
                    ) {
                        Ok(request) => {
                            update_footer_text(
                                ui,
                                "NATIVE LINUX SELECTED - EXITING UEFI BOOT SERVICES",
                            )?;

                            render_ui(renderer, ui, layout)
                                .map_err(|_| Status::ABORTED)?;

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
            Ok(Some(event)) => {
                match handle_input_event(
                    event,
                    ui,
                    renderer,
                    layout
                ) {
                    Ok(Some(request)) => {
                        return Ok(request)
                    }

                    Ok(None) => {}

                    Err(status) => {
                        return Err(InputLoopFailure::Ui {
                            event,
                            status,
                        });
                    }
                }
            }

            Ok(None) => {
                boot::stall(30_000);
            }

            Err(error) => {
                return Err(InputLoopFailure::Keyboard(
                    error.status(),
                ));
            }
        }
    }
}

pub fn run() -> Status {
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

    let mut storage = match StorageManager::discover() {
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
        Ok(request) => {
            __sios_x86_64_exit_boot_services_stage(request)
        }

        Err(InputLoopFailure::Keyboard(status)) => {
            report_error(
                "UEFI Keyboard protocol failed.",
                status,
            );

            status
        }

        Err(InputLoopFailure::Ui { event, status }) => {
            let message = format!(
                "Boot UI failed while handling: {:?}",
                event,
            );

            report_error(
                &message,
                status,
            );

            status
        }
    }
}
