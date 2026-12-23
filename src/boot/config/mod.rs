mod cmdline;
mod cursor;
mod error;
mod parser;
mod selector;
mod timeout;

use alloc::vec::Vec;

use super::{BootEntry, BootEntryId, BootError, BootResult};

pub use error::{ConfigError, ConfigErrorKind, ConfigResult};

pub use timeout::TimeoutPanel;

pub const MAX_CONFIG_SIZE: usize = 64 * 1024;

pub const MAX_BOOT_ENTRIES: usize = 128;

pub const MAX_INITRD_COUNT: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootConfig {
    entries: Vec<BootEntry>,

    default_entry: Option<BootEntryId>,

    timeout_seconds: u16,

    timeout_panel: Option<TimeoutPanel>,
}

impl BootConfig {
    pub fn parse(source: &str) -> ConfigResult<Self> {
        parser::parse(source)
    }

    pub fn new(
        entries: Vec<BootEntry>,
        default_entry: Option<BootEntryId>,
        timeout_seconds: u16,
    ) -> BootResult<Self> {
        if entries.is_empty() {
            return Err(BootError::NoEntries);
        }

        if !entries.iter().any(BootEntry::is_enabled) {
            return Err(BootError::NoBootableEntries);
        }

        for (index, entry) in entries.iter().enumerate() {
            for other in &entries[..index] {
                if other.id() == entry.id() {
                    return Err(BootError::DuplicateEntryId);
                }

                if other.button() == entry.button() {
                    return Err(BootError::DuplicateButton);
                }
            }
        }

        if timeout_seconds != 0 && default_entry.is_none() {
            return Err(BootError::DefaultEntryNotFound);
        }

        if let Some(id) = default_entry {
            let entry = entries
                .iter()
                .find(|entry| entry.id() == id)
                .ok_or(BootError::DefaultEntryNotFound)?;

            if !entry.is_enabled() {
                return Err(BootError::DefaultEntryDisabled);
            }
        }

        Ok(Self {
            entries,
            default_entry,
            timeout_seconds,

            timeout_panel: None,
        })
    }

    pub fn entries(&self) -> &[BootEntry] {
        &self.entries
    }

    pub const fn default_entry(&self) -> Option<BootEntryId> {
        self.default_entry
    }

    pub const fn timeout_seconds(&self) -> u16 {
        self.timeout_seconds
    }

    pub fn timeout_panel(&self) -> Option<&TimeoutPanel> {
        self.timeout_panel.as_ref()
    }

    pub(super) fn set_timeout_panel(&mut self, panel: TimeoutPanel) {
        self.timeout_panel = Some(panel);
    }

    pub fn entry_for_button(&self, button: &str) -> Option<&BootEntry> {
        self.entries.iter().find(|entry| entry.button() == button)
    }
}
