use alloc::string::String;

use core::fmt::{self, Write};

use super::{ConfigErrorKind, ConfigResult, cursor::Cursor};

const PLACEHOLDER: &str = "{timeout}";

const DEFAULT_TEXT: &str = "Boot in {timeout}s";

const MAX_TEMPLATE_LEN: usize = 200;

const MAX_ID_LEN: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeoutPanel {
    id: Option<String>,

    text: String,
}

impl TimeoutPanel {
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn render(&self, seconds: u16, output: &mut impl Write) -> fmt::Result {
        let Some((prefix, suffix)) = self.text.split_once(PLACEHOLDER) else {
            return Err(fmt::Error);
        };

        output.write_str(prefix)?;

        write!(output, "{}", seconds)?;

        output.write_str(suffix)
    }
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID_LEN
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_template(value: &str) -> bool {
    if value.len() > MAX_TEMPLATE_LEN {
        return false;
    }

    let Some((prefix, suffix)) = value.split_once(PLACEHOLDER) else {
        return false;
    };

    !prefix.contains(['{', '}']) && !suffix.contains(['{', '}'])
}

pub(super) fn parse_panel(cursor: &mut Cursor<'_>) -> ConfigResult<(TimeoutPanel, Option<u16>)> {
    let mut id = None;
    let mut text = None;
    let mut duration = None;

    while !cursor.consume(b'}') {
        if cursor.eof() {
            return Err(cursor.error(ConfigErrorKind::UnexpectedEnd));
        }

        let key = cursor.word()?;

        cursor.colon()?;

        match key {
            "id" if id.is_none() => {
                let value = cursor.string()?;

                if !valid_id(value) {
                    return Err(cursor.error(ConfigErrorKind::InvalidTimeoutId));
                }

                id = Some(String::from(value));
            }

            "text" if text.is_none() => {
                let value = cursor.string()?;

                if !valid_template(value) {
                    return Err(cursor.error(ConfigErrorKind::InvalidTimeoutText));
                }

                text = Some(String::from(value));
            }

            "duration" if duration.is_none() => {
                duration = Some(cursor.timeout()?);
            }

            "id" | "text" | "duration" => {
                return Err(cursor.error(ConfigErrorKind::DuplicateField));
            }

            _ => {
                return Err(cursor.error(ConfigErrorKind::UnknownField));
            }
        }
    }

    Ok((
        TimeoutPanel {
            id,

            text: text.unwrap_or_else(|| String::from(DEFAULT_TEXT)),
        },
        duration,
    ))
}
