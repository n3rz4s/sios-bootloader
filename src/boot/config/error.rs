use core::fmt;

use crate::boot::BootError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigErrorKind {
    UnexpectedToken,
    UnexpectedEnd,

    ExpectedBootBlock,
    ExpectedEntryBlock,
    ExpectedColon,
    ExpectedIdentifier,
    ExpectedString,

    UnterminatedString,
    InvalidString,
    InvalidNumber,
    InvalidTimeoutId,
    InvalidTimeout,
    InvalidTimeoutText,

    InvalidPath,
    InvalidVolume,
    InvalidPartUuid,
    InvalidButton,
    InvalidTarget,
    InvalidRootUuid,

    ConflictingRoot,

    MissingId,
    MissingText,
    MissingButton,
    MissingKernel,
    MissingImage,
    MissingDefault,
    MissingTimeoutDuration,

    DuplicateField,
    DuplicateButton,
    DuplicateTimeoutDuration,
    DuplicateTimeoutPanel,

    TimeoutIdConflict,

    UnknownField,

    TooManyEntries,
    TooManyInitrds,

    TrailingInput,

    OutOfMemory,

    Boot(BootError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigError {
    pub kind: ConfigErrorKind,

    pub offset: usize,
}

impl ConfigError {
    pub const fn new(kind: ConfigErrorKind, offset: usize) -> Self {
        Self { kind, offset }
    }

    pub fn location(&self, source: &str) -> (usize, usize) {
        let offset = self.offset.min(source.len());

        let prefix = source.get(..offset).unwrap_or("");

        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;

        let column = prefix
            .rsplit_once('\n')
            .map_or(prefix, |(_, tail)| tail)
            .chars()
            .count()
            + 1;

        (line, column)
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} at byte {}", self.kind, self.offset,)
    }
}

pub type ConfigResult<T> = Result<T, ConfigError>;
