use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootError {
    EmptyEntryName,
    EntryNameTooLong,

    InvalidButton,
    DuplicateButton,

    InvalidPath,
    PathTooLong,

    EmbeddedNul,

    DuplicateEntryId,

    DefaultEntryNotFound,
    DefaultEntryDisabled,

    NoEntries,
    NoBootableEntries,

    EntryNotFound,
    EntryDisabled,
}

pub type BootResult<T> = Result<T, BootError>;

impl fmt::Display for BootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyEntryName => "Boot entry name is empty",

            Self::EntryNameTooLong => "Boot entry name is too long",

            Self::InvalidButton => "Invalid button identifier",

            Self::DuplicateButton => "Duplicate button identifier",

            Self::InvalidPath => "Invalid boot path",

            Self::PathTooLong => "Boot path is too long",

            Self::EmbeddedNul => "Embedded NUL character",

            Self::DuplicateEntryId => "Duplicate boot entry ID",

            Self::DefaultEntryNotFound => "Default boot entry does not exist",

            Self::DefaultEntryDisabled => "Default boot entry is disabled",

            Self::NoEntries => "No boot entries",

            Self::NoBootableEntries => "No enabled boot entries",

            Self::EntryNotFound => "Boot entry not found",

            Self::EntryDisabled => "Boot entry is disabled",
        };

        f.write_str(message)
    }
}

impl core::error::Error for BootError {}
