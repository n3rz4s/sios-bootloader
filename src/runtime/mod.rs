mod config;
mod console;
mod countdown;
mod dispatch;
mod error;
mod events;
mod menu;
mod native;
mod tui;

use core::convert::Infallible;

use uefi::{Status, boot, helpers};

use crate::boot::{StorageManager, x86_64::serial};

use error::{RuntimeError, RuntimeResult};

fn __sios_uefi_initialize() -> RuntimeResult<()> {
    helpers::init()
        .map_err(|error| RuntimeError::new("Cannot initialize UEFI helpers", error.status()))?;

    boot::set_watchdog_timer(0, 0x10000, None)
        .map_err(|error| RuntimeError::new("Cannot disable UEFI watchdog", error.status()))?;

    Ok(())
}

fn execute() -> RuntimeResult<Infallible> {
    __sios_uefi_initialize()?;

    let mut storage = StorageManager::discover()
        .map_err(|error| RuntimeError::new("Storage discovery failed", error.status()))?;

    let manager = config::load(&mut storage)?;

    let request = dispatch::run(manager, storage)?;

    native::boot(request)
}

pub fn run() -> Status {
    serial::init();

    serial::write_line(format_args!("[SIOS] Bootloader runtime entered",));

    match execute() {
        Ok(never) => match never {},

        Err(error) => {
            if error.stage != "Invalid boot configuration" {
                console::report(error);
            }

            error.status
        }
    }
}
