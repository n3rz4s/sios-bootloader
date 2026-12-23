use core::fmt;

use uefi::Status;

#[derive(Debug, Clone, Copy)]
pub struct RuntimeError {
    pub stage: &'static str,

    pub status: Status,

    pub reported: bool,
}

impl RuntimeError {
    pub const fn new(stage: &'static str, status: Status) -> Self {
        Self {
            stage,
            status,
            reported: false,
        }
    }

    pub const fn invalid(stage: &'static str) -> Self {
        Self::new(stage, Status::INVALID_PARAMETER)
    }

    pub const fn aborted(stage: &'static str) -> Self {
        Self::new(stage, Status::ABORTED)
    }

    pub const fn allocation(stage: &'static str) -> Self {
        Self::new(stage, Status::OUT_OF_RESOURCES)
    }

    pub const fn reported(mut self) -> Self {
        self.reported = true;

        self
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({:?})", self.stage, self.status,)
    }
}

pub type RuntimeResult<T> = Result<T, RuntimeError>;

pub trait RuntimeContext<T> {
    fn context(self, stage: &'static str) -> RuntimeResult<T>;
}

impl<T, E: fmt::Debug> RuntimeContext<T> for Result<T, E> {
    fn context(self, stage: &'static str) -> RuntimeResult<T> {
        self.map_err(|error| {
            crate::boot::x86_64::serial::write_line(
                format_args!("[ERROR] {}: {:?}", stage, error,),
            );

            RuntimeError::aborted(stage)
        })
    }
}
