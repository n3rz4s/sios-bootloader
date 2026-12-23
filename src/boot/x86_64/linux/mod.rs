pub mod boot_params;
pub mod command_line;
pub mod compatibility;
pub mod e820;
pub mod error;
pub mod header;
pub mod image;
pub mod initrd_placement;
pub mod kernel_placement;
pub mod protocol;

mod setup_data;

pub(crate) mod handoff;

pub use boot_params::{BootParams, BootParamsBuilder, BootParamsError, E820Entry, EfiBootInfo};

pub use kernel_placement::{KernelPlacement, KernelPlacementError};

pub use initrd_placement::{InitrdPlacement, InitrdPlacementError};

pub use command_line::{KernelCommandLine, KernelCommandLineError};

pub use error::KernelImageError;

pub use header::{
    BOOT_FLAG, BootProtocolVersion, LOAD_HIGH, LinuxImageKind, SetupHeader, XLF_5LEVEL,
    XLF_5LEVEL_ENABLED, XLF_CAN_BE_LOADED_ABOVE_4G, XLF_EFI_HANDOVER_32, XLF_EFI_HANDOVER_64,
    XLF_KERNEL_64,
};

pub use image::{KernelPayloadFormat, LinuxKernelImage};

pub use protocol::{E820MemoryType, SecureBootMode};

pub use e820::{E820Map, E820MapError};

pub(crate) use setup_data::__sios_linux_write_e820_extension;

pub use compatibility::{
    __sios_x86_64_validate_compatibility, KernelCapabilities, LAST_KNOWN_PROTOCOL,
    ProtocolCompatibility,
};
