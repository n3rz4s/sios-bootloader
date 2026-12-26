use alloc::{format, vec::Vec};

use crate::{
    boot::{BootManager, StorageManager},
    firmware,
    graphics::{Color, FrameBuffer, Rect, Renderer},
    input::InputEvent,
    ui::{
        Button, Dimension, ElementId, Label, LayoutEngine, LayoutResult, List, Panel, UiTree,
        paint, paint_region,
    },
};

use super::{
    countdown::CountdownText,
    error::{RuntimeError, RuntimeResult},
    events::{self, BootEvent},
};

const CAPACITY: usize = 32;

const BACKGROUND: Color = Color::rgb(12, 9, 25);

const NAVIGATION: &str = "ARROWS: NAVIGATE - ENTER: SELECT";

struct MenuPage {
    tree: UiTree<CAPACITY>,

    layout: LayoutResult<CAPACITY>,

    buttons: Vec<ElementId>,

    footer: ElementId,

    timeout_binding: Option<(alloc::string::String, ElementId)>,

    first: usize,

    rows: usize,
}

impl MenuPage {
    fn build(manager: &BootManager, storage: &StorageManager, viewport: Rect) -> Option<Self> {
        let rows = (viewport.height.saturating_sub(176) / 62) as usize;

        let rows = rows.min(CAPACITY - 6);

        if rows == 0 {
            return None;
        }

        let first = manager.selected_index() / rows * rows;

        let mut tree = UiTree::new();

        let root = tree.create_root().ok()?;

        let mut panel = Panel::new();

        panel.set_style((*panel.style()).with_padding(24).with_gap(14));

        let panel = tree.create_element(root, panel).ok()?;

        let mut title = Label::new("SIOS Bootloader").ok()?;

        title.set_style(
            (*title.style())
                .with_height(Dimension::Pixels(34))
                .with_font_scale(3)
                .with_foreground(Color::WHITE),
        );

        tree.create_element(panel, title).ok()?;

        let subtitle = format!(
            "UEFI: {} volumes / {} devices / {} GPT",
            storage.volume_count(),
            storage.block_device_count(),
            storage.gpt_disk_count(),
        );

        let mut subtitle = Label::new(&subtitle).ok()?;

        subtitle.set_style(
            (*subtitle.style())
                .with_height(Dimension::Pixels(24))
                .with_foreground(Color::rgb(170, 155, 195)),
        );

        tree.create_element(panel, subtitle).ok()?;

        let list = tree.create_element(panel, List::new()).ok()?;

        let mut buttons = Vec::new();

        buttons.try_reserve_exact(rows).ok()?;

        for entry in manager.entries().iter().skip(first).take(rows) {
            let mut button = Button::new(entry.name()).ok()?;

            let scale =
                if entry.name().len() * 12 + 24 <= viewport.width.saturating_sub(64) as usize {
                    2
                } else {
                    1
                };

            button.set_style(
                (*button.style())
                    .with_height(Dimension::Pixels(56))
                    .with_font_scale(scale),
            );

            button.set_enabled(entry.is_enabled());

            buttons.push(tree.create_element(list, button).ok()?);
        }

        let mut footer = Label::new(NAVIGATION).ok()?;

        footer.set_style(
            (*footer.style())
                .with_height(Dimension::Pixels(18))
                .with_foreground(Color::rgb(137, 124, 158)),
        );

        let footer = tree.create_element(panel, footer).ok()?;

        let timeout_binding = manager
            .timeout_panel()
            .and_then(|panel| panel.id())
            .filter(|_| manager.timeout_seconds() != 0)
            .map(|id| (alloc::string::String::from(id), footer));

        let layout = LayoutEngine::compute(&tree, viewport).ok()?;

        let mut page = Self {
            tree,
            layout,
            buttons,
            footer,

            timeout_binding,

            first,
            rows,
        };

        for slot in 0..page.buttons.len() {
            page.style(slot, first + slot == manager.selected_index())
                .ok()?;
        }

        Some(page)
    }

    fn style(&mut self, slot: usize, selected: bool) -> RuntimeResult<()> {
        let id = *self
            .buttons
            .get(slot)
            .ok_or_else(|| RuntimeError::invalid("Invalid button slot"))?;

        let element = self
            .tree
            .element_mut(id)
            .map_err(|_| RuntimeError::aborted("Invalid UI element"))?;

        let style = *element.style();

        let style = if selected {
            style
                .with_background(Color::rgb(91, 61, 135))
                .with_opacity(255)
                .with_border(2, 12, Color::rgb(190, 150, 255))
        } else {
            style
                .with_background(Color::rgb(48, 36, 67))
                .with_opacity(145)
                .with_border(1, 10, Color::rgba(130, 160, 210, 190))
        };

        element.set_style(style);

        Ok(())
    }

    fn countdown(&mut self, renderer: &mut Renderer<'_, '_>, text: &str) -> RuntimeResult<()> {
        let id = self
            .timeout_binding
            .as_ref()
            .map(|(_, element)| *element)
            .unwrap_or(self.footer);

        let element = self
            .tree
            .element_mut(id)
            .map_err(|_| RuntimeError::aborted("Invalid countdown element"))?;

        if element.text() == text {
            return Ok(());
        }

        element
            .set_text(text)
            .map_err(|_| RuntimeError::invalid("Countdown text too long"))?;

        self.redraw(renderer, id)
    }

    fn render(&self, renderer: &mut Renderer<'_, '_>) -> RuntimeResult<()> {
        renderer.clear(BACKGROUND);

        paint(renderer, &self.tree, &self.layout)
            .map_err(|_| RuntimeError::aborted("Menu rendering failed"))
    }

    fn redraw(&self, renderer: &mut Renderer<'_, '_>, id: ElementId) -> RuntimeResult<()> {
        let rect = self
            .layout
            .rect(id)
            .ok_or_else(|| RuntimeError::aborted("Missing element layout"))?;

        paint_region(renderer, &self.tree, &self.layout, rect, BACKGROUND)
            .map_err(|_| RuntimeError::aborted("Region rendering failed"))
    }

    fn footer(&mut self, renderer: &mut Renderer<'_, '_>, text: &str) -> RuntimeResult<()> {
        let element = self
            .tree
            .element_mut(self.footer)
            .map_err(|_| RuntimeError::aborted("Invalid footer element"))?;

        if element.text() == text {
            return Ok(());
        }

        element
            .set_text(text)
            .map_err(|_| RuntimeError::invalid("Footer text is too long"))?;

        self.redraw(renderer, self.footer)
    }

    fn update_selection(
        &mut self,
        renderer: &mut Renderer<'_, '_>,
        old: usize,
        new: usize,
    ) -> RuntimeResult<bool> {
        if new / self.rows != self.first / self.rows {
            return Ok(false);
        }

        if old != new {
            for index in [old, new] {
                let slot = index
                    .checked_sub(self.first)
                    .ok_or_else(|| RuntimeError::invalid("Invalid menu selection"))?;

                self.style(slot, index == new)?;

                self.redraw(renderer, self.buttons[slot])?;
            }
        }

        self.footer(renderer, NAVIGATION)?;

        Ok(true)
    }
}


fn draw_graphics(
    framebuffer: &mut FrameBuffer<'_>,

    page: &mut Option<MenuPage>,

    manager: &BootManager,
    storage: &StorageManager,

    old: Option<usize>,
    footer: &str,
) -> RuntimeResult<()> {
    {
        let mut renderer = Renderer::new(framebuffer);

        let (width, height) = renderer.dimensions();

        let viewport = Rect::new(
            (width / 8) as i32,
            (height / 8) as i32,

            width - width / 4,
            height - height / 4,
        );

        let rebuild = match (page.as_mut(), old) {
            (None, _) => true,

            (Some(page), Some(index)) => {
                !page.update_selection(
                    &mut renderer,
                    index,
                    manager.selected_index(),
                )?
            }

            _ => false,
        };

        if rebuild {
            *page = None;

            let new_page = MenuPage::build(
                manager,
                storage,
                viewport,
            )
            .ok_or_else(|| {
                RuntimeError::aborted(
                    "Cannot construct boot menu",
                )
            })?;

            new_page.render(&mut renderer)?;

            *page = Some(new_page);
        }

        if let Some(page) = page {
            page.countdown(
                &mut renderer,
                footer,
            )?;
        }
    }

    framebuffer
        .present()
        .map_err(|error| {
            RuntimeError::new(
                "Display update failed",
                error.status(),
            )
        })
}

fn interact(
    manager: &mut BootManager,

    timeout: &mut u16,
    message: &mut &str,

    mut draw: impl FnMut(
        &BootManager,
        Option<usize>,
        &str,
    ) -> RuntimeResult<()>,
) -> RuntimeResult<()> {
    let mut countdown = CountdownText::new();

    let mut old = None;

    loop {
        let footer = if *timeout != 0 {
            countdown.render(
                manager.timeout_panel(),
                *timeout,
            )?
        } else if !message.is_empty() {
            *message
        } else {
            NAVIGATION
        };

        draw(
            manager,
            old,
            footer,
        )?;

        let event = events::__sios_uefi_wait(
            *timeout,

            |remaining| {
                *timeout = remaining;

                draw(
                    manager,

                    None,

                    countdown.render(
                        manager.timeout_panel(),
                        remaining,
                    )?,
                )
            },
        )?;

        match event {
            BootEvent::Expired => {
                crate::boot::x86_64::serial::write_line(
                    format_args!(
                        "[BOOT] Autoboot entry ID={}",
                        manager.selected_entry().id().value(),
                    ),
                );

                return Ok(());
            }

            BootEvent::Input(InputEvent::Confirm) => {
                return Ok(());
            }

            BootEvent::Input(input) => {
                *timeout = 0;

                *message = "";

                old = Some(manager.selected_index());

                match input {
                    InputEvent::Up => {
                        manager.select_previous();
                    }

                    InputEvent::Down => {
                        manager.select_next();
                    }

                    InputEvent::Cancel => {}

                    InputEvent::Confirm => {
                        return Ok(());
                    }
                }
            }
        }
    }
}

pub(super) fn run(
    manager: &mut BootManager,
    storage: &StorageManager,

    mut timeout: u16,
    mut message: &str,
) -> RuntimeResult<()> {
    let result = firmware::with_graphics(
        |framebuffer| {
            let mut page = None;

            let mut failed = false;

            let result = interact(
                manager,

                &mut timeout,
                &mut message,

                |manager, old, footer| {
                    let result = draw_graphics(
                        framebuffer,

                        &mut page,

                        manager,
                        storage,

                        old,
                        footer,
                    );

                    if let Err(error) = &result {
                        crate::boot::x86_64::serial::write_line(
                            format_args!(
                                "[VIDEO] {}",
                                error,
                            ),
                        );

                        failed = true;
                    }

                    result
                },
            );

            if failed {
                None
            } else {
                Some(result)
            }
        },
    );

    if let Some(result) = result {
        return result;
    }

    crate::boot::x86_64::serial::write_line(
        format_args!("[VIDEO] TUI"),
    );

    super::tui::with_panel(|| {
        let mut first_frame = true;

        interact(
            manager,

            &mut timeout,
            &mut message,

            |manager, _, footer| {
                let result = super::tui::draw(
                    manager,

                    footer,

                    first_frame,
                );

                first_frame = false;

                result
            },
        )
    })
}