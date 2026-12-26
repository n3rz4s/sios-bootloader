use core::fmt::{self, Write};

core::arch::global_asm!(include_str!("asm/serial.asm"), options(att_syntax),);

unsafe extern "efiapi" {
    fn __sios_x86_64_serial_init();
    fn __sios_x86_64_serial_write_byte(byte: u8);
}

pub(crate) fn init() {
    unsafe {
        __sios_x86_64_serial_init();
    }
}

struct SerialWriter;

impl Write for SerialWriter {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        for byte in value.bytes() {
            unsafe {
                __sios_x86_64_serial_write_byte(byte);
            }
        }

        Ok(())
    }
}

pub(crate) fn write_line(args: fmt::Arguments<'_>) {
    let mut writer = SerialWriter;

    let _ = writer.write_fmt(args);
    let _ = writer.write_str("\r\n");
}

pub(crate) fn __sios_x86_64_serial_write(
    text: &str,
) {
    let mut writer = SerialWriter;

    let _ = writer.write_str(text);
}