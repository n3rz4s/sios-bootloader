core::arch::global_asm!(
    include_str!("asm/halt.asm"),
);

unsafe extern "C" {
    pub(crate) fn __sios_x86_64_halt() -> !;
}