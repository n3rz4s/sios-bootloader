use crate::boot::x86_64::{PhysicalAddress, memory::PAGE_SIZE};

core::arch::global_asm!(
    include_str!("../asm/linux_handoff.asm"),
    options(att_syntax),
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LinuxHandoffError {
    InvalidTrampolineRange,
    AddressOverflow,
}

unsafe extern "efiapi" {
    pub(crate) fn __sios_x86_64_linux_handoff(
        cr3: u64,
        entry_point: u64,
        boot_params: u64,
        stack_top: u64,
    ) -> !;
}

unsafe extern "C" {
    static __sios_x86_64_linux_handoff_start: u8;
    static __sios_x86_64_linux_handoff_end: u8;
}

pub(crate) fn __sios_x86_64_linux_handoff_region()
-> Result<(PhysicalAddress, u64), LinuxHandoffError> {
    let start = unsafe { core::ptr::addr_of!(__sios_x86_64_linux_handoff_start) as u64 };

    let end = unsafe { core::ptr::addr_of!(__sios_x86_64_linux_handoff_end) as u64 };

    if end <= start {
        return Err(LinuxHandoffError::InvalidTrampolineRange);
    }

    let aligned_start = start & !(PAGE_SIZE - 1);

    let aligned_end = end
        .checked_add(PAGE_SIZE - 1)
        .ok_or(LinuxHandoffError::AddressOverflow)?
        & !(PAGE_SIZE - 1);

    let length = aligned_end
        .checked_sub(aligned_start)
        .ok_or(LinuxHandoffError::AddressOverflow)?;

    if length == 0 {
        return Err(LinuxHandoffError::InvalidTrampolineRange);
    }

    Ok((PhysicalAddress::new(aligned_start), length))
}
