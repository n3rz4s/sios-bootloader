use uefi::{
    boot::{
        self,
        MemoryType,
    },
    mem::memory_map::MemoryMapOwned,
};


pub(crate) unsafe fn __sios_uefi_exit_boot_services() -> MemoryMapOwned {
    unsafe {
        boot::exit_boot_services(Some(MemoryType::LOADER_DATA))
    }
}