use super::{BootConfig, BootEntry, BootEntryId, BootError, BootResult};

#[derive(Debug)]
pub struct BootManager {
    config: BootConfig,

    selected_index: usize,
}

impl BootManager {
    pub fn new(config: BootConfig) -> BootResult<Self> {
        let entries = config.entries();

        let selected_index = match config.default_entry() {
            Some(id) => entries
                .iter()
                .position(|entry| entry.id() == id && entry.is_enabled()),

            None => entries.iter().position(BootEntry::is_enabled),
        }
        .ok_or(BootError::NoBootableEntries)?;

        Ok(Self {
            config,
            selected_index,
        })
    }

    pub fn entries(&self) -> &[BootEntry] {
        self.config.entries()
    }

    pub const fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn selected_entry(&self) -> &BootEntry {
        &self.entries()[self.selected_index]
    }

    pub const fn timeout_seconds(&self) -> u16 {
        self.config.timeout_seconds()
    }

    pub fn timeout_panel(&self) -> Option<&super::config::TimeoutPanel> {
        self.config.timeout_panel()
    }

    pub fn entry_for_button(&self, button: &str) -> Option<&BootEntry> {
        self.config.entry_for_button(button)
    }

    pub fn select_by_button(&mut self, button: &str) -> BootResult<&BootEntry> {
        let id = self
            .entry_for_button(button)
            .ok_or(BootError::EntryNotFound)?
            .id();

        self.select_by_id(id)
    }

    pub fn select_by_id(&mut self, id: BootEntryId) -> BootResult<&BootEntry> {
        let index = self
            .entries()
            .iter()
            .position(|entry| entry.id() == id)
            .ok_or(BootError::EntryNotFound)?;

        if !self.entries()[index].is_enabled() {
            return Err(BootError::EntryDisabled);
        }

        self.selected_index = index;

        Ok(self.selected_entry())
    }

    pub fn select_next(&mut self) -> &BootEntry {
        self.move_selection(true);

        self.selected_entry()
    }

    pub fn select_previous(&mut self) -> &BootEntry {
        self.move_selection(false);

        self.selected_entry()
    }

    fn move_selection(&mut self, forward: bool) {
        let count = self.entries().len();

        let mut index = self.selected_index;

        for _ in 0..count {
            index = if forward {
                if index + 1 == count { 0 } else { index + 1 }
            } else if index == 0 {
                count - 1
            } else {
                index - 1
            };

            if self.entries()[index].is_enabled() {
                self.selected_index = index;

                break;
            }
        }
    }
}
