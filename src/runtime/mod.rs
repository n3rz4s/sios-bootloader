use alloc::{format, string::String, vec::Vec};

use core::{cell::RefCell, fmt::Write, ptr::NonNull};

use uefi::{Status, boot, helpers, proto::console::text::Input, system};

use uefi::mem::memory_map::MemoryMap as UefiMemoryMap;

use crate::{
    boot::{
        BootConfig, BootManager, BootParams, BootParamsBuilder, BootTarget, InitrdPlacement,
        KernelCommandLine, KernelPlacement, LinuxKernelImage, LinuxNativeTarget, MemoryRegion,
        MemoryRegionKind, PAGE_SIZE, PhysicalAddress, PhysicalPageAllocator, SetupHeader,
        StorageManager,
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

fn inspect_native_kernel(storage: &mut StorageManager, target: &LinuxNativeTarget) -> String {
    const MAX_KERNEL_SIZE: usize = 128 * 1024 * 1024;
    const MAX_INITRD_SIZE: usize = 512 * 1024 * 1024;

    let kernel_path = target.kernel_path().as_str();

    let kernel_bytes =
        match read_unique_storage_file(storage, kernel_path, MAX_KERNEL_SIZE, "Kernel") {
            Ok(bytes) => bytes,
            Err(error) => return error,
        };

    let initrd_bytes = match read_initrd_bundle(storage, target, MAX_INITRD_SIZE) {
        Ok(bytes) => bytes,
        Err(error) => return error,
    };

    stage_native_kernel_in_uefi_memory(&kernel_bytes, &initrd_bytes, target.command_line())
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

fn prepare_native_boot(
    kernel_bytes: &[u8],
    initrd_bytes: &[u8],
    header: &SetupHeader,
    command_line: &KernelCommandLine,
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

fn stage_native_kernel_in_uefi_memory(
    kernel_bytes: &[u8],
    initrd_bytes: &[u8],
    command_line_value: &str,
) -> String {
    const MAX_MEMORY_DESCRIPTORS: usize = 1024;
    const MAX_PHYSICAL_ALLOCATIONS: usize = 2;

    let image = match LinuxKernelImage::parse(kernel_bytes) {
        Ok(image) => image,
        Err(error) => {
            return format!("Kernel parse failed: {:?}", error);
        }
    };

    if let Err(error) = image.validate_native_x86_64() {
        return format!("Unsupported Linux kernel: {:?}", error);
    }

    let header = image.header();

    let command_line = match KernelCommandLine::new(command_line_value, header) {
        Ok(command_line) => command_line,
        Err(error) => {
            return format!("Command line validation failed: {:?}", error);
        }
    };

    let mut memory_regions = Vec::new();

    if memory_regions
        .try_reserve_exact(MAX_MEMORY_DESCRIPTORS)
        .is_err()
    {
        return String::from("Cannot reserve memory map buffer.");
    }

    let mut allocator = match PhysicalPageAllocator::with_capacity(
        MAX_MEMORY_DESCRIPTORS,
        MAX_PHYSICAL_ALLOCATIONS,
    ) {
        Ok(allocator) => allocator,
        Err(error) => {
            return format!("Physical allocator init failed: {:?}", error);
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

    for descriptor in memory_map.entries() {
        if descriptor.page_count == 0 {
            continue;
        }

        let Some(length) = descriptor.page_count.checked_mul(PAGE_SIZE) else {
            return String::from("UEFI memory descriptor overflow.");
        };

        if memory_regions.len() == memory_regions.capacity() {
            return String::from("UEFI memory map buffer exhausted.");
        }

        let kind = if descriptor.ty == boot::MemoryType::CONVENTIONAL {
            MemoryRegionKind::Usable
        } else {
            MemoryRegionKind::Reserved
        };

        let region =
            match MemoryRegion::new(PhysicalAddress::new(descriptor.phys_start), length, kind) {
                Ok(region) => region,
                Err(error) => {
                    return format!("Invalid UEFI memory region: {:?}", error);
                }
            };

        memory_regions.push(region);
    }

    if let Err(error) = allocator.initialize_from_regions(&mut memory_regions) {
        return format!("Physical memory map rejected: {:?}", error);
    }
    let prepared = match prepare_native_boot(
        kernel_bytes,
        initrd_bytes,
        header,
        &command_line,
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

    drop(initrd_pages);
    drop(kernel_pages);

    format!(
        "PHYS STAGE OK K={:#x} I={:#x} INITRD={}B KALLOC={}B MAP={}",
        kernel_address, initrd_address, initrd_size, kernel_size, descriptor_count,
    )
}

fn handle_input_event(
    event: InputEvent,
    ui: &mut BootUi,
    renderer: &mut Renderer<'_, '_>,
    layout: &LayoutResult<UI_CAPACITY>,
) -> Result<(), Status> {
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
                BootTarget::LinuxNative(target) => inspect_native_kernel(&mut ui._storage, &target),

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

    Ok(())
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
) -> Result<(), InputLoopFailure> {
    loop {
        match read_event(input) {
            Ok(Some(event)) => {
                if let Err(status) = handle_input_event(event, ui, renderer, layout) {
                    return Err(InputLoopFailure::Ui { event, status });
                }
            }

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

    match input_status {
        Ok(()) => Status::SUCCESS,

        Err(InputLoopFailure::Keyboard(status)) => {
            report_error("UEFI keyboard protocol failed.", status);

            status
        }

        Err(InputLoopFailure::Ui { event, status }) => {
            let message = format!("Boot UI failed while handling {:?}.", event,);

            report_error(&message, status);

            status
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;

    use crate::boot::{
        KernelPlacement, MemoryRegion, MemoryRegionKind, PhysicalAddress, PhysicalPageAllocator,
    };

    fn put_u16(image: &mut [u8], offset: usize, value: u16) {
        image[offset..offset + 2].copy_from_slice(&value.to_le_bytes())
    }

    fn put_u32(image: &mut [u8], offset: usize, value: u32) {
        image[offset..offset + 4].copy_from_slice(&value.to_le_bytes())
    }

    fn put_u64(image: &mut [u8], offset: usize, value: u64) {
        image[offset..offset + 8].copy_from_slice(&value.to_le_bytes())
    }

    fn make_kernel(command_line_size: u32) -> Vec<u8> {
        let mut image = vec![0u8; 4096];

        image[0x1F1] = 1;

        put_u32(&mut image, 0x1F4, 64);
        put_u16(&mut image, 0x1FE, 0xAA55);

        image[0x200] = 0xEB;
        image[0x201] = 0x6A;

        image[0x202..0x206].copy_from_slice(b"HdrS");

        put_u16(&mut image, 0x206, 0x020F);

        image[0x211] = 1;

        put_u32(&mut image, 0x22C, u32::MAX);
        put_u32(&mut image, 0x230, 0x200000);

        image[0x234] = 1;
        image[0x235] = 12;

        put_u16(&mut image, 0x236, 0x0003);

        put_u32(&mut image, 0x238, command_line_size);
        put_u32(&mut image, 0x248, 0);
        put_u32(&mut image, 0x24C, 0);

        put_u64(&mut image, 0x258, 0x2000000);

        put_u32(&mut image, 0x260, 0x400000);

        image
    }

    #[test]
    fn runtime_accepts_valid_native_kernel() {
        let image = make_kernel(2047);

        let result = inspect_native_kernel_image(&image, "quiet");

        assert!(result.starts_with("KERNEL OK: BZIMAGE X64 P2.15"),);

        assert!(result.contains("BP=4096"),);

        assert!(result.contains("CMD=5"),);
    }

    #[test]
    fn runtime_rejects_invalid_kernel_image() {
        let image = vec![0u8; 4096];

        let result = inspect_native_kernel_image(&image, "quiet");

        assert!(result.starts_with("Kernel parse failed:"),);
    }

    #[test]
    fn runtime_rejects_command_line_exceeding_kernel_limit() {
        let image = make_kernel(4);

        let result = inspect_native_kernel_image(&image, "quiet");

        assert_eq!(result, "Command line validation failed: TooLong",);
    }

    #[test]
    fn runtime_kernel_placement_integrates_allocator_and_zero_page() {
        let image = make_kernel(2047);

        let parsed_image = LinuxKernelImage::parse(&image).unwrap();

        parsed_image.validate_native_x86_64().unwrap();

        let header = parsed_image.header();

        let regions = [MemoryRegion::new(
            PhysicalAddress::new(0x1000000),
            0x4000000,
            MemoryRegionKind::Usable,
        )
        .unwrap()];

        let mut allocator = PhysicalPageAllocator::new(&regions).unwrap();

        let placement = KernelPlacement::allocate(&image, &header, &mut allocator).unwrap();

        assert_eq!(placement.load_address().as_u64(), 0x2000000,);

        let mut builder = BootParamsBuilder::new(&image, &header).unwrap();

        builder
            .set_kernel_placement(placement.load_address(), placement.alignment() as u32)
            .unwrap();

        let boot_params = builder.build();

        assert_eq!(boot_params.code32_start(), placement.load_address().low32(),);

        assert_eq!(boot_params.kernel_alignment(), placement.alignment() as u32,);

        let mut destination = vec![0xAA; placement.allocation_size() as usize];

        placement.copy_into(&image, &mut destination).unwrap();

        assert_eq!(&destination[..1024], &image[1024..2048],);

        assert!(destination[1024..].iter().all(|byte| *byte == 0),);

        assert_eq!(allocator.allocation_count(), 1,);
    }

    #[test]
    fn runtime_kernel_and_initrd_placement_integrates_allocator_and_zero_page() {
        let kernel_bytes = make_kernel(2047);
        let initrd_bytes = vec![0x5A; 5001];

        let image = LinuxKernelImage::parse(&kernel_bytes).unwrap();
        image.validate_native_x86_64().unwrap();

        let header = image.header();

        let command_line = KernelCommandLine::new("quiet", header).unwrap();

        let mut regions = vec![
            MemoryRegion::new(
                PhysicalAddress::new(0x1000000),
                0x4000000,
                MemoryRegionKind::Usable,
            )
            .unwrap(),
        ];

        let mut allocator = PhysicalPageAllocator::with_capacity(8, 2).unwrap();

        allocator.initialize_from_regions(&mut regions).unwrap();

        let prepared = prepare_native_boot(
            &kernel_bytes,
            &initrd_bytes,
            header,
            &command_line,
            &mut allocator,
        )
        .unwrap();

        assert_eq!(prepared.kernel.load_address().as_u64(), 0x2000000,);

        let initrd = prepared.initrd.as_ref().unwrap();

        assert_eq!(prepared.boot_params.initrd_address(), initrd.address(),);

        assert_eq!(
            prepared.boot_params.initrd_size(),
            initrd_bytes.len() as u64,
        );

        assert_eq!(
            prepared.boot_params.code32_start(),
            prepared.kernel.load_address().low32(),
        );

        assert_eq!(
            prepared.boot_params.kernel_alignment(),
            prepared.kernel.alignment() as u32,
        );

        assert_eq!(prepared.command_line_size, command_line.len(),);

        let mut kernel_destination = vec![0xAA; prepared.kernel.allocation_size() as usize];

        prepared
            .kernel
            .copy_into(&kernel_bytes, &mut kernel_destination)
            .unwrap();

        assert_eq!(&kernel_destination[..1024], &kernel_bytes[1024..2048],);

        assert!(kernel_destination[1024..].iter().all(|byte| *byte == 0));

        let mut initrd_destination = vec![0xAA; initrd.allocation_size() as usize];

        initrd
            .copy_into(&initrd_bytes, &mut initrd_destination)
            .unwrap();

        assert_eq!(
            &initrd_destination[..initrd_bytes.len()],
            initrd_bytes.as_slice(),
        );

        assert!(
            initrd_destination[initrd_bytes.len()..]
                .iter()
                .all(|byte| *byte == 0)
        );

        assert_eq!(allocator.allocation_count(), 2);
    }
}