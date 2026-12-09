pub mod memory_map;
pub mod page_table_memory;

pub(crate) mod exit_boot_services;

pub use memory_map::{UefiMemoryMapError, UefiMemoryMapSnapshot, UefiMemoryRegion, UefiMemoryType};

pub use page_table_memory::UefiPageTableMemory;

pub(crate) use exit_boot_services::__sios_uefi_exit_boot_services;