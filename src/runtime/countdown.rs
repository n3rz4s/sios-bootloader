use core::fmt::{self, Write};

use crate::boot::config::TimeoutPanel;

use super::error::{RuntimeError, RuntimeResult};

const CAPACITY: usize = 255;

pub(super) struct CountdownText {
    buffer: [u8; CAPACITY],

    length: usize,
}

impl CountdownText {
    pub const fn new() -> Self {
        Self {
            buffer: [0; CAPACITY],
            length: 0,
        }
    }

    pub fn render(&mut self, panel: Option<&TimeoutPanel>, seconds: u16) -> RuntimeResult<&str> {
        self.length = 0;

        match panel {
            Some(panel) => panel.render(seconds, self),

            None => {
                write!(self, "Boot in {}s", seconds,)
            }
        }
        .map_err(|_| RuntimeError::invalid("Cannot format countdown text"))?;

        core::str::from_utf8(&self.buffer[..self.length])
            .map_err(|_| RuntimeError::invalid("Invalid countdown UTF-8"))
    }
}

impl Write for CountdownText {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let end = self.length.checked_add(value.len()).ok_or(fmt::Error)?;

        let destination = self.buffer.get_mut(self.length..end).ok_or(fmt::Error)?;

        destination.copy_from_slice(value.as_bytes());

        self.length = end;

        Ok(())
    }
}
