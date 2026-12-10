use uefi::{system, table::cfg};

use crate::boot::x86_64::PhysicalAddress;

pub(crate) fn __sios_uefi_find_acpi_rsdp() -> Option<PhysicalAddress> {
    system::with_config_table(|entries| {
        let entry = entries
            .iter()
            .find(|entry| entry.guid == cfg::ACPI2_GUID)
            .or_else(|| entries.iter().find(|entry| entry.guid == cfg::ACPI_GUID))?;

        let address = entry.address as u64;

        if address == 0 {
            return None;
        }

        Some(PhysicalAddress::new(address))
    })
}
