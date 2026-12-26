use alloc::{
    format,
    string::String,
};

use uefi::{
    CString16,
    system,

    proto::console::text::{
        Color,
        Output,
    },
};

use crate::boot::BootManager;

use super::error::{
    RuntimeError,
    RuntimeResult,
};

const PANEL_WIDTH: usize = 54;

const MAX_VISIBLE_ENTRIES: usize = 10;

const TITLE: &str = "SIOS Bootloader";

const WINDOW: Option<(usize, usize)> =
    if option_env!("SIOS_QEMU_VC").is_some() {
        Some((271, 52))
    } else {
        None
    };

fn origin(
    limit: usize,
    visible: usize,
    size: usize,
) -> usize {
    (visible.saturating_sub(size) / 2)
        .min(limit.saturating_sub(size))
}

fn __sios_text(
    output: &mut Output,

    x: usize,
    y: usize,

    text: &str,

    foreground: Color,
    background: Color,
) -> RuntimeResult<()> {
    let string = CString16::try_from(text)
        .map_err(|_| {
            RuntimeError::invalid("Invalid TUI text")
        })?;

    let _ = output.set_color(
        foreground,
        background,
    );

    output
        .set_cursor_position(x, y)
        .map_err(|error| {
            RuntimeError::new(
                "TUI cursor positioning failed",
                error.status(),
            )
        })?;

    output
        .output_string_lossy(&string)
        .map_err(|error| {
            RuntimeError::new(
                "TUI output failed",
                error.status(),
            )
        })
}

pub(super) fn with_panel(
    run: impl FnOnce() -> RuntimeResult<()>,
) -> RuntimeResult<()> {
    use crate::boot::x86_64::serial::{
        __sios_x86_64_serial_write as raw,
    };

    let visible = system::with_stdout(|output| {
        let visible = output.cursor_visible();

        let _ = output.enable_cursor(false);

        visible
    });

    if WINDOW.is_some() {
        raw("\x1b[?25l");
    }

    let result = run();

    system::with_stdout(|output| {
        let _ = output.set_color(
            Color::LightGray,
            Color::Black,
        );

        let _ = output.enable_cursor(visible);
    });

    if WINDOW.is_some() && visible {
        raw("\x1b[?25h");
    }

    result
}

pub(super) fn draw(
    manager: &BootManager,

    footer: &str,

    first_frame: bool,
) -> RuntimeResult<()> {
    use Color::*;

    system::with_stdout(|output| {
        let (columns, rows) = output
            .current_mode()
            .ok()
            .flatten()
            .map(|mode| {
                (
                    mode.columns(),
                    mode.rows(),
                )
            })
            .unwrap_or((80, 25));

        let (visible_width, visible_height) =
            WINDOW.unwrap_or((columns, rows));

        let width = columns
            .min(visible_width)
            .saturating_sub(2)
            .min(PANEL_WIDTH);

        let capacity = rows
            .min(visible_height)
            .saturating_sub(6)
            .min(MAX_VISIBLE_ENTRIES);

        if width < 10 || capacity == 0 {
            return Err(RuntimeError::invalid(
                "TUI console too small",
            ));
        }

        let entries = manager.entries();

        let selected = manager.selected_index();

        let slots = entries.len().min(capacity);

        let first = selected / capacity * capacity;

        let height = slots + 6;

        let x = origin(
            columns - 1,
            visible_width,
            width,
        );

        let y = origin(
            rows,
            visible_height,
            height,
        );

        let inner = width - 2;

        if first_frame {
            let _ = output.set_color(
                LightGray,
                Black,
            );

            output.clear().map_err(|error| {
                RuntimeError::new(
                    "TUI clear failed",
                    error.status(),
                )
            })?;
        }

        let border = format!(
            "+{}+",
            "-".repeat(inner),
        );

        for index in 0..height {
            let row = y + index;

            if index == 0
                || index == 2
                || index == height - 3
                || index == height - 1
            {
                __sios_text(
                    output,

                    x,
                    row,

                    &border,

                    LightMagenta,
                    Black,
                )?;

                continue;
            }

            let (
                prefix,
                label,
                foreground,
                background,
            ) = if index == 1 {
                (
                    "",
                    TITLE,
                    White,
                    Black,
                )
            } else if index == height - 2 {
                (
                    "",
                    footer,
                    LightCyan,
                    Black,
                )
            } else {
                let entry_index = first + index - 3;

                match entries.get(entry_index) {
                    Some(entry)
                        if entry_index == selected =>
                    {
                        (
                            "> ",
                            entry.name(),
                            White,
                            Magenta,
                        )
                    }

                    Some(entry)
                        if entry.is_enabled() =>
                    {
                        (
                            "  ",
                            entry.name(),
                            LightGray,
                            Black,
                        )
                    }

                    Some(entry) => {
                        (
                            "x ",
                            entry.name(),
                            DarkGray,
                            Black,
                        )
                    }

                    None => {
                        (
                            "",
                            "",
                            LightGray,
                            Black,
                        )
                    }
                }
            };

            let text: String = prefix
                .chars()
                .chain(label.chars())
                .take(inner - 2)
                .map(|character| {
                    if character.is_control()
                        || character.len_utf16() > 1
                    {
                        '?'
                    } else {
                        character
                    }
                })
                .collect();

            let line = format!("{text:^inner$}");

            __sios_text(
                output,

                x,
                row,

                "|",

                LightMagenta,
                Black,
            )?;

            __sios_text(
                output,

                x + 1,
                row,

                &line,

                foreground,
                background,
            )?;

            __sios_text(
                output,

                x + width - 1,
                row,

                "|",

                LightMagenta,
                Black,
            )?;
        }

        let _ = output.set_color(
            LightGray,
            Black,
        );

        let _ = output.set_cursor_position(0, 0);

        Ok(())
    })
}