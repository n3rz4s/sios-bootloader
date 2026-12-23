pub mod config;
pub mod efi;
pub mod entry;
pub mod error;
pub mod manager;
pub mod storage;
pub mod x86_64;

pub use config::{BootConfig, ConfigError, ConfigErrorKind, ConfigResult};

pub use entry::{
    BootEntry, BootEntryId, BootEntryKind, BootPath, BootTarget, EfiTarget, LinuxNativeTarget,
};

pub use error::{BootError, BootResult};

pub use manager::BootManager;

pub use storage::{
    BlockDevice, DevicePathInfo, DirectoryEntry, DirectoryListing, FileMetadata, GptDisk, GptError,
    GptHeader, GptPartition, GptPartitionKind, GptScanFailure, GptTable, StorageFailure,
    StorageManager, StorageResult, StorageStage, StorageVolume, VolumeSelectionError,
    VolumeSelector,
};

pub use efi::{EfiLoadError, EfiLoadResult, EfiLoadStage, chainload};

pub use x86_64::linux::{
    BootParams, BootParamsBuilder, BootParamsError, BootProtocolVersion, E820Entry, E820Map,
    E820MapError, E820MemoryType, EfiBootInfo, InitrdPlacement, InitrdPlacementError,
    KernelCommandLine, KernelCommandLineError, KernelImageError, KernelPayloadFormat,
    KernelPlacement, KernelPlacementError, LinuxImageKind, LinuxKernelImage, SecureBootMode,
    SetupHeader,
};

pub use x86_64::PhysicalAddress;

pub use x86_64::memory::{
    AllocationRequest, AllocationStrategy, MemoryError, MemoryRegion, MemoryRegionKind, PAGE_SIZE,
    PAGE_TABLE_ENTRIES, PageTable, PageTableBuilder, PageTableEntry, PageTableError,
    PageTableFlags, PageTableStorage, PageTableStorageError, PageTableTranslation,
    PagingCapabilities, PagingMode, PhysicalPageAllocator, PhysicalRange,
};

pub use x86_64::uefi::{
    UefiMemoryMapError, UefiMemoryMapSnapshot, UefiMemoryRegion, UefiMemoryType, UefiPageBuffer,
    UefiPageBufferError, UefiPageTableMemory,
};
