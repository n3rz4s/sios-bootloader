use uefi::Status;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeSelector {
    SelfVolume,

    PartUuid([u8; 16]),

    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeSelectionError {
    SelfVolumeUnvailable,
    SelfVolumeNotFound,

    PartUuidNotFound,
    PartUuidAmbiguous,

    FileNotFound,
    FileAmbiguous,

    ProbeFailed(Status),

    InvalidVolumeIndex,
}

impl VolumeSelectionError {
    pub const fn status(self) -> Status {
        match self {
            Self::SelfVolumeUnvailable
            | Self::SelfVolumeNotFound
            | Self::PartUuidNotFound
            | Self::FileNotFound => Status::NOT_FOUND,

            Self::PartUuidAmbiguous | Self::FileAmbiguous => Status::INVALID_PARAMETER,

            Self::ProbeFailed(status) => status,

            Self::InvalidVolumeIndex => Status::DEVICE_ERROR,
        }
    }
}
