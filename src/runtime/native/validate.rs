use core::fmt;

use crate::boot::{PAGE_SIZE, UefiMemoryMapSnapshot};

use super::PreparedHandoff;

#[derive(Debug, Clone, Copy)]
pub(super) enum ValidationError {
    Buffer(&'static str),

    AcpiRsdp,

    Trampoline,

    PageTable(usize),

    InvalidCr3,

    InvalidStack,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Buffer(name) => {
                write!(f, "{} is outside the final UEFI memory map", name,)
            }

            Self::AcpiRsdp => f.write_str("ACPI RSDP is outside the final UEFI memory map"),

            Self::Trampoline => {
                f.write_str("Linux handoff trampoline is outside the final UEFI memory map")
            }

            Self::PageTable(index) => {
                write!(
                    f,
                    "Page table frame #{} is outside the final UEFI memory map",
                    index,
                )
            }

            Self::InvalidCr3 => f.write_str("Invalid CR3 root page table address"),

            Self::InvalidStack => f.write_str("Invalid Linux transition stack"),
        }
    }
}

pub(super) fn __sios_x86_64_validate_final_map(
    map: &UefiMemoryMapSnapshot,
    prepared: &PreparedHandoff,
) -> Result<(), ValidationError> {
    for (name, range) in prepared.buffers.ranges() {
        if !map.covers_range(range.start.as_u64(), range.length) {
            return Err(ValidationError::Buffer(name));
        }
    }

    if let Some(rsdp) = prepared.rsdp {
        if !map.covers_range(rsdp.start.as_u64(), rsdp.length) {
            return Err(ValidationError::AcpiRsdp);
        }
    }

    if !map.covers_range(
        prepared.trampoline.start.as_u64(),
        prepared.trampoline.length,
    ) {
        return Err(ValidationError::Trampoline);
    }

    let mut root_found = false;

    for (index, frame) in prepared.tables.frame_addresses().enumerate() {
        if !map.covers_range(frame.as_u64(), PAGE_SIZE) {
            return Err(ValidationError::PageTable(index));
        }

        if frame == prepared.cr3 {
            root_found = true;
        }
    }

    if !root_found || prepared.cr3.as_u64() == 0 || prepared.cr3.as_u64() % PAGE_SIZE != 0 {
        return Err(ValidationError::InvalidCr3);
    }

    let stack = &prepared.buffers.stack;

    let expected_top = stack
        .physical_address()
        .as_u64()
        .checked_add(stack.byte_len() as u64)
        .ok_or(ValidationError::InvalidStack)?;

    if prepared.stack_top != expected_top || prepared.stack_top % 16 != 0 {
        return Err(ValidationError::InvalidStack);
    }

    Ok(())
}
