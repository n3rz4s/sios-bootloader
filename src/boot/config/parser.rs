use alloc::{string::String, vec::Vec};

use crate::boot::{
    BootEntry, BootEntryId, BootPath, BootTarget, EfiTarget, LinuxNativeTarget, VolumeSelector,
};

use super::{
    BootConfig, ConfigErrorKind, ConfigResult, MAX_BOOT_ENTRIES, MAX_INITRD_COUNT, cursor::Cursor,
    selector::parse_volume,
};

#[derive(Default)]
struct EntryBuilder<'a> {
    id: Option<u32>,

    text: Option<&'a str>,
    button: Option<&'a str>,

    kind: Option<&'a str>,

    kernel: Option<BootPath>,
    image: Option<BootPath>,

    initrd: Vec<BootPath>,

    root_uuid: Option<&'a str>,

    args: Option<&'a str>,

    volume: Option<VolumeSelector>,
}

fn parse_path(cursor: &mut Cursor<'_>) -> ConfigResult<BootPath> {
    let value = cursor.string()?;

    if !value.starts_with('/')
        || value.contains('\\')
        || value[1..]
            .split('/')
            .any(|part| matches!(part, "" | "." | ".."))
    {
        return Err(cursor.error(ConfigErrorKind::InvalidPath));
    }

    BootPath::new(value).map_err(|error| cursor.error(ConfigErrorKind::Boot(error)))
}

fn parse_entry(cursor: &mut Cursor<'_>) -> ConfigResult<BootEntry> {
    if !cursor.consume(b'{') {
        return Err(cursor.error(ConfigErrorKind::ExpectedEntryBlock));
    }

    let mut entry = EntryBuilder::default();

    while !cursor.consume(b'}') {
        if cursor.eof() {
            return Err(cursor.error(ConfigErrorKind::UnexpectedEnd));
        }

        let key = cursor.word()?;

        cursor.colon()?;

        match key {
            "id" if entry.id.is_none() => {
                entry.id = Some(cursor.number()?);
            }

            "text" if entry.text.is_none() => {
                entry.text = Some(cursor.string()?);
            }

            "button" if entry.button.is_none() => {
                entry.button = Some(cursor.string()?);
            }

            "type" if entry.kind.is_none() => {
                entry.kind = Some(cursor.word()?);
            }

            "kernel" if entry.kernel.is_none() => {
                entry.kernel = Some(parse_path(cursor)?);
            }

            "image" if entry.image.is_none() => {
                entry.image = Some(parse_path(cursor)?);
            }

            "args" if entry.args.is_none() => {
                entry.args = Some(cursor.string()?);
            }

            "volume" if entry.volume.is_none() => {
                let value = cursor.string()?;

                entry.volume = Some(parse_volume(value).map_err(|kind| cursor.error(kind))?);
            }

            "initrd" => {
                if entry.initrd.len() >= MAX_INITRD_COUNT {
                    return Err(cursor.error(ConfigErrorKind::TooManyInitrds));
                }

                entry
                    .initrd
                    .try_reserve(1)
                    .map_err(|_| cursor.error(ConfigErrorKind::OutOfMemory))?;

                entry.initrd.push(parse_path(cursor)?);
            }

            "root-uuid" if entry.root_uuid.is_none() => {
                entry.root_uuid = Some(cursor.string()?);
            }

            "id" | "text" | "button" | "type" | "kernel" | "image" | "args" | "volume"
            | "root-uuid" => {
                return Err(cursor.error(ConfigErrorKind::DuplicateField));
            }

            _ => {
                return Err(cursor.error(ConfigErrorKind::UnknownField));
            }
        }
    }

    let id = entry
        .id
        .ok_or_else(|| cursor.error(ConfigErrorKind::MissingId))?;

    let text = entry
        .text
        .ok_or_else(|| cursor.error(ConfigErrorKind::MissingText))?;

    let button = entry
        .button
        .ok_or_else(|| cursor.error(ConfigErrorKind::MissingButton))?;

    let selector = entry.volume.unwrap_or(VolumeSelector::SelfVolume);

    let target = match entry.kind {
        Some("linux") if entry.image.is_none() => {
            let kernel = entry
                .kernel
                .ok_or_else(|| cursor.error(ConfigErrorKind::MissingKernel))?;

            let command_line = super::cmdline::build(entry.root_uuid, entry.args)
                .map_err(|kind| cursor.error(kind))?;

            let target = LinuxNativeTarget::new(kernel, entry.initrd, command_line)
                .map_err(|error| cursor.error(ConfigErrorKind::Boot(error)))?
                .with_volume_selector(selector);

            BootTarget::LinuxNative(target)
        }

        Some("stub") if entry.kernel.is_none() && entry.initrd.is_empty() => {
            let image = entry
                .image
                .ok_or_else(|| cursor.error(ConfigErrorKind::MissingImage))?;

            let options = if entry.root_uuid.is_some() || entry.args.is_some() {
                Some(
                    super::cmdline::build(entry.root_uuid, entry.args)
                        .map_err(|kind| cursor.error(kind))?,
                )
            } else {
                None
            };

            let target = EfiTarget::new(image, options)
                .map_err(|error| cursor.error(ConfigErrorKind::Boot(error)))?
                .with_volume_selector(selector);

            BootTarget::LinuxEfiStub(target)
        }

        Some("efi")
            if entry.kernel.is_none() && entry.initrd.is_empty() && entry.root_uuid.is_none() =>
        {
            let image = entry
                .image
                .ok_or_else(|| cursor.error(ConfigErrorKind::MissingImage))?;

            let target = EfiTarget::new(image, entry.args.map(String::from))
                .map_err(|error| cursor.error(ConfigErrorKind::Boot(error)))?
                .with_volume_selector(selector);

            BootTarget::EfiChainload(target)
        }

        _ => {
            return Err(cursor.error(ConfigErrorKind::InvalidTarget));
        }
    };

    BootEntry::new(BootEntryId::new(id), text, button, target)
        .map_err(|error| cursor.error(ConfigErrorKind::Boot(error)))
}

pub(super) fn parse(source: &str) -> ConfigResult<BootConfig> {
    let mut cursor = Cursor::new(source);

    if cursor.word()? != "boot" || !cursor.consume(b'{') {
        return Err(cursor.error(ConfigErrorKind::ExpectedBootBlock));
    }

    let mut entries = Vec::new();

    let mut default = None;

    let mut timeout: Option<u16> = None;

    let mut timeout_panel = None;

    while !cursor.consume(b'}') {
        if cursor.eof() {
            return Err(cursor.error(ConfigErrorKind::UnexpectedEnd));
        }

        match cursor.word()? {
            "entry" => {
                if entries.len() >= MAX_BOOT_ENTRIES {
                    return Err(cursor.error(ConfigErrorKind::TooManyEntries));
                }

                entries
                    .try_reserve(1)
                    .map_err(|_| cursor.error(ConfigErrorKind::OutOfMemory))?;

                entries.push(parse_entry(&mut cursor)?);
            }

            "default" if default.is_none() => {
                cursor.colon()?;

                default = Some(BootEntryId::new(cursor.number()?));
            }

            "timeout" => {
                if cursor.consume(b'{') {
                    if timeout_panel.is_some() {
                        return Err(cursor.error(ConfigErrorKind::DuplicateTimeoutPanel));
                    }

                    let (panel, duration) = super::timeout::parse_panel(&mut cursor)?;

                    if let Some(seconds) = duration {
                        if timeout.is_some() {
                            return Err(cursor.error(ConfigErrorKind::DuplicateTimeoutDuration));
                        }

                        timeout = Some(seconds);
                    }

                    timeout_panel = Some(panel);
                } else {
                    cursor.colon()?;

                    if timeout.is_some() {
                        return Err(cursor.error(ConfigErrorKind::DuplicateTimeoutDuration));
                    }

                    timeout = Some(cursor.timeout()?);
                }
            }

            "default" => {
                return Err(cursor.error(ConfigErrorKind::DuplicateField));
            }

            _ => {
                return Err(cursor.error(ConfigErrorKind::UnknownField));
            }
        }
    }

    if !cursor.eof() {
        return Err(cursor.error(ConfigErrorKind::TrailingInput));
    }

    if timeout_panel.is_some() && timeout.is_none() {
        return Err(cursor.error(ConfigErrorKind::MissingTimeoutDuration));
    }

    let timeout = timeout.unwrap_or(0);

    if timeout != 0 && default.is_none() {
        return Err(cursor.error(ConfigErrorKind::MissingDefault));
    }

    let mut config = BootConfig::new(entries, default, timeout)
        .map_err(|error| cursor.error(ConfigErrorKind::Boot(error)))?;

    if let Some(panel) = timeout_panel {
        if let Some(id) = panel.id() {
            if config.entry_for_button(id).is_some() {
                return Err(cursor.error(ConfigErrorKind::TimeoutIdConflict));
            }
        }

        config.set_timeout_panel(panel);
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    use alloc::format;

    const ENTRY: &str = r#"
        entry {
            id: 1
            type: linux
            text: "CachyOS"
            button: "cachyos"
            kernel: "/vmlinuz-linux-cachyos"
        }
    "#;

    #[test]
    fn parse_native_linux() {
        let source = format!("boot {{ default: 1 timeout: 5s {} }}", ENTRY,);

        let config = parse(&source).unwrap();

        assert_eq!(config.entries().len(), 1);

        assert_eq!(config.timeout_seconds(), 5);

        assert_eq!(config.default_entry(), Some(BootEntryId::new(1)),);

        assert_eq!(config.entries()[0].button(), "cachyos",);
    }

    #[test]
    fn reject_duplicate_id() {
        let second = ENTRY.replace("\"cachyos\"", "\"recovery\"");

        let source = format!("boot {{ {} {} }}", ENTRY, second,);

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_duplicate_button() {
        let second = ENTRY.replace("id: 1", "id: 2");

        let source = format!("boot {{ {} {} }}", ENTRY, second,);

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_missing_default() {
        let source = format!("boot {{ default: 99 {} }}", ENTRY,);

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_autoboot_without_default() {
        let source = format!("boot {{ timeout: 5s {} }}", ENTRY,);

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_incomplete_block() {
        let source = format!("boot {{ {}", ENTRY,);

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_unknown_fields() {
        let source = format!("boot {{ unknown: 123 {} }}", ENTRY,);

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_path_traversal() {
        let entry = ENTRY.replace("/vmlinuz-linux-cachyos", "/../kernel");

        let source = format!("boot {{ {} }}", entry,);

        assert!(parse(&source).is_err());
    }

    #[test]
    fn parse_multiple_initrds() {
        let source = r#"
            boot {
                entry {
                    id: 1
                    type: linux
                    text: "Arch Linux"
                    button: "arch"

                    kernel: "/vmlinuz-linux"

                    initrd: "/amd-ucode.img"
                    initrd: "/initramfs-linux.img"
                }
            }
        "#;

        let config = parse(source).unwrap();

        let BootTarget::LinuxNative(target) = config.entries()[0].target() else {
            panic!("Expected native Linux");
        };

        assert_eq!(target.initrd_paths().len(), 2,);

        assert_eq!(target.initrd_paths()[0].as_str(), "/amd-ucode.img",);

        assert_eq!(target.initrd_paths()[1].as_str(), "/initramfs-linux.img",);
    }

    #[test]
    fn parse_efi_chainloader() {
        let source = r#"
            boot {
                entry {
                    id: 2
                    type: efi

                    text: "Windows"
                    button: "windows"

                    volume: "auto"

                    image: "/EFI/Microsoft/Boot/bootmgfw.efi"
                }
            }
        "#;

        let config = parse(source).unwrap();

        let BootTarget::EfiChainload(target) = config.entries()[0].target() else {
            panic!("Expected EFI chainloader");
        };

        assert_eq!(target.volume_selector(), VolumeSelector::Auto,);
    }

    #[test]
    fn parse_root_uuid() {
        let source = r#"
            boot {
                entry {
                    id: 1
                    type: linux

                    text: "Linux"
                    button: "linux"

                    kernel: "/vmlinuz-linux"

                    root-uuid: "1234-ABCD"

                    args: "rw quiet"
                }
            }
        "#;

        let config = parse(source).unwrap();

        let BootTarget::LinuxNative(target) = config.entries()[0].target() else {
            panic!("Expected Linux native target");
        };

        assert_eq!(target.command_line(), "root=UUID=1234-ABCD rw quiet",);
    }

    #[test]
    fn parse_timeout_panel() {
        let source = format!(
            r#"
                boot {{
                    default: 1

                    timeout {{
                        id: "boot-timeout"
                        duration: 15s
                        text: "Boot in {{timeout}}s"
                    }}

                    {}
                }}
            "#,
            ENTRY,
        );

        let config = parse(&source).unwrap();

        assert_eq!(config.timeout_seconds(), 15);

        let panel = config.timeout_panel().unwrap();

        assert_eq!(panel.id(), Some("boot-timeout"),);

        let mut output = String::new();

        panel.render(12, &mut output).unwrap();

        assert_eq!(output, "Boot in 12s");
    }

    #[test]
    fn legacy_timeout_with_panel() {
        let source = format!(
            r#"
                boot {{
                    default: 1
                    timeout: 15s

                    timeout {{
                        text: "Starting in {{timeout}}s"
                    }}

                    {}
                }}
            "#,
            ENTRY,
        );

        let config = parse(&source).unwrap();

        assert_eq!(config.timeout_seconds(), 15);

        assert!(config.timeout_panel().is_some());
    }

    #[test]
    fn reject_duplicate_duration() {
        let source = format!(
            r#"
                boot {{
                    default: 1
                    timeout: 15s

                    timeout {{
                        duration: 5s
                    }}

                    {}
                }}
            "#,
            ENTRY,
        );

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_invalid_timeout_placeholder() {
        let source = format!(
            r#"
                boot {{
                    default: 1

                    timeout {{
                        duration: 15s
                        text: "Boot in {{unknown}}s"
                    }}

                    {}
                }}
            "#,
            ENTRY,
        );

        assert!(parse(&source).is_err());
    }

    #[test]
    fn reject_timeout_button_id_conflict() {
        let source = format!(
            r#"
                boot {{
                    default: 1

                    timeout {{
                        id: "cachyos"
                        duration: 15s
                    }}

                    {}
                }}
            "#,
            ENTRY,
        );

        assert!(parse(&source).is_err());
    }
}
