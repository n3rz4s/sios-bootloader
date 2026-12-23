use alloc::string::String;

use super::ConfigErrorKind;

const MAX_ROOT_UUID_LEN: usize = 128;

fn validate_root_uuid(value: &str) -> Result<(), ConfigErrorKind> {
    if value.is_empty()
        || value.len() > MAX_ROOT_UUID_LEN
        || value.starts_with('-')
        || value.ends_with('-')
        || value.contains("--")
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err(ConfigErrorKind::InvalidRootUuid);
    }

    Ok(())
}

fn contains_root_argument(args: &str) -> bool {
    args.split_ascii_whitespace()
        .take_while(|argument| *argument != "--")
        .any(|argument| argument.trim_start_matches('"').starts_with("root="))
}

pub(super) fn build(
    root_uuid: Option<&str>,
    args: Option<&str>,
) -> Result<String, ConfigErrorKind> {
    let args = args.unwrap_or("");

    let Some(uuid) = root_uuid else {
        let mut result = String::new();

        result
            .try_reserve_exact(args.len())
            .map_err(|_| ConfigErrorKind::OutOfMemory)?;

        result.push_str(args);

        return Ok(result);
    };

    validate_root_uuid(uuid)?;

    if contains_root_argument(args) {
        return Err(ConfigErrorKind::ConflictingRoot);
    }

    const PREFIX: &str = "root=UUID=";

    let length = PREFIX
        .len()
        .checked_add(uuid.len())
        .and_then(|length| length.checked_add(args.len()))
        .and_then(|length| length.checked_add(1))
        .ok_or(ConfigErrorKind::OutOfMemory)?;

    let mut result = String::new();

    result
        .try_reserve_exact(length)
        .map_err(|_| ConfigErrorKind::OutOfMemory)?;

    result.push_str(PREFIX);
    result.push_str(uuid);

    if !args.is_empty() {
        result.push(' ');
        result.push_str(args);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_uuid_with_args() {
        let result = build(Some("1234-ABCD"), Some("rw quiet")).unwrap();

        assert_eq!(result, "root=UUID=1234-ABCD rw quiet",);
    }

    #[test]
    fn root_uuid_without_args() {
        let result = build(Some("1234-ABCD"), None).unwrap();

        assert_eq!(result, "root=UUID=1234-ABCD",);
    }

    #[test]
    fn preserve_legacy_command_line() {
        let result = build(None, Some("root=/dev/sda2 rw")).unwrap();

        assert_eq!(result, "root=/dev/sda2 rw",);
    }

    #[test]
    fn reject_duplicate_root() {
        assert_eq!(
            build(Some("1234-ABCD"), Some("root=/dev/sda2 rw"),),
            Err(ConfigErrorKind::ConflictingRoot),
        );
    }

    #[test]
    fn reject_command_line_injection() {
        assert_eq!(
            build(Some("1234 rw debug"), None,),
            Err(ConfigErrorKind::InvalidRootUuid),
        );
    }
}
