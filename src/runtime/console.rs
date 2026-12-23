use core::fmt::Write;

use uefi::system;

use crate::boot::x86_64::serial;

use super::error::RuntimeError;

pub(super) fn clear() {
    system::with_stdout(|stdout| {
        let _ = stdout.clear();
    });
}

pub(super) fn report(error: RuntimeError) {
    serial::write_line(format_args!("[SIOS][ERROR] {}", error,));

    system::with_stdout(|stdout| {
        let _ = stdout.clear();

        let _ = writeln!(stdout, "SIOS Bootloader");
        let _ = writeln!(stdout);
        let _ = writeln!(stdout, "{}", error.stage);
        let _ = writeln!(stdout, "Status: {:?}", error.status,);
    });
}

pub(super) fn config_error(
    line: usize,
    column: usize,
    error: crate::boot::config::ConfigErrorKind,
) {
    serial::write_line(format_args!(
        "[CONFIG] config.sios:{}:{}: {:?}",
        line, column, error,
    ));

    system::with_stdout(|stdout| {
        let _ = stdout.clear();

        let _ = writeln!(stdout, "SIOS Bootloader");
        let _ = writeln!(stdout);
        let _ = writeln!(stdout, "config.sios:{}:{}", line, column,);

        let _ = writeln!(stdout, "{:?}", error);
    });
}
