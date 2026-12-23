use super::error::{ConfigError, ConfigErrorKind, ConfigResult};

pub(super) struct Cursor<'a> {
    source: &'a str,

    offset: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(source: &'a str) -> Self {
        let offset = if source.starts_with('\u{feff}') { 3 } else { 0 };

        Self { source, offset }
    }

    pub fn error(&self, kind: ConfigErrorKind) -> ConfigError {
        ConfigError::new(kind, self.offset)
    }

    fn remaining(&self) -> &'a str {
        &self.source[self.offset..]
    }

    fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.offset).copied()
    }

    pub fn skip(&mut self) {
        loop {
            while self.peek().is_some_and(|byte| byte.is_ascii_whitespace()) {
                self.offset += 1;
            }

            if self.peek() != Some(b'#') {
                return;
            }

            let remaining = self.remaining();

            self.offset += remaining.find('\n').unwrap_or(remaining.len());
        }
    }

    pub fn eof(&mut self) -> bool {
        self.skip();

        self.offset == self.source.len()
    }

    pub fn consume(&mut self, expected: u8) -> bool {
        self.skip();

        if self.peek() != Some(expected) {
            return false;
        }

        self.offset += 1;

        true
    }

    pub fn colon(&mut self) -> ConfigResult<()> {
        if self.consume(b':') {
            Ok(())
        } else {
            Err(self.error(ConfigErrorKind::ExpectedColon))
        }
    }

    pub fn word(&mut self) -> ConfigResult<&'a str> {
        self.skip();

        let start = self.offset;

        while let Some(byte) = self.peek() {
            if !byte.is_ascii_alphanumeric() && !matches!(byte, b'_' | b'-') {
                break;
            }

            self.offset += 1;
        }

        if self.offset == start {
            return Err(self.error(ConfigErrorKind::ExpectedIdentifier));
        }

        Ok(&self.source[start..self.offset])
    }

    pub fn string(&mut self) -> ConfigResult<&'a str> {
        self.skip();

        let quote = match self.peek() {
            Some(b'"') => '"',
            Some(b'\'') => '\'',

            _ => {
                return Err(self.error(ConfigErrorKind::ExpectedString));
            }
        };

        self.offset += 1;

        let remaining = self.remaining();

        let length = remaining
            .find(quote)
            .ok_or_else(|| self.error(ConfigErrorKind::UnterminatedString))?;

        let value = &remaining[..length];

        if value.chars().any(char::is_control) {
            return Err(self.error(ConfigErrorKind::InvalidString));
        }

        self.offset += length + 1;

        Ok(value)
    }

    pub fn number(&mut self) -> ConfigResult<u32> {
        self.word()?
            .parse::<u32>()
            .map_err(|_| self.error(ConfigErrorKind::InvalidNumber))
    }

    pub fn timeout(&mut self) -> ConfigResult<u16> {
        let value = self.word()?;

        let seconds = value
            .strip_suffix('s')
            .ok_or_else(|| self.error(ConfigErrorKind::InvalidTimeout))?;

        seconds
            .parse::<u16>()
            .map_err(|_| self.error(ConfigErrorKind::InvalidTimeout))
    }
}
