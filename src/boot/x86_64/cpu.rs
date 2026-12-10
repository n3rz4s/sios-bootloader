core::arch::global_asm!(
    include_str!("asm/halt.asm"),
    include_str!("asm/paging_control.asm"),
    options(att_syntax),
);

unsafe extern "C" {
    pub(crate) fn __sios_x86_64_halt() -> !;
    pub(crate) fn __sios_x86_64_read_cr4() -> u64;
}
