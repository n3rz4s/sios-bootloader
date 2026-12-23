use crate::boot::{self, BootManager, BootTarget, StorageManager, x86_64::serial};

use super::{console, error::RuntimeResult, menu, native::NativeBootRequest};

pub(super) fn run(
    mut manager: BootManager,
    mut storage: StorageManager,
) -> RuntimeResult<NativeBootRequest> {
    let mut timeout = manager.timeout_seconds();

    let mut message = "";

    loop {
        menu::run(&mut manager, &storage, timeout, message)?;

        timeout = 0;

        let entry = manager.selected_entry();

        serial::write_line(format_args!(
            "[BOOT] ID={} BUTTON={} TARGET={:?}",
            entry.id().value(),
            entry.button(),
            entry.kind(),
        ));

        match entry.target() {
            BootTarget::LinuxNative(target) => {
                match NativeBootRequest::load(&mut storage, target) {
                    Ok(request) => {
                        return Ok(request);
                    }

                    Err(error) => {
                        serial::write_line(format_args!("[NATIVE] {}", error,));

                        message = error.stage;
                    }
                }
            }

            BootTarget::LinuxEfiStub(target) | BootTarget::EfiChainload(target) => {
                console::clear();

                message = match boot::chainload(&mut storage, target) {
                    Ok(()) => "EFI APPLICATION RETURNED",

                    Err(error) => {
                        serial::write_line(format_args!(
                            "[EFI] {:?}: {:?}",
                            error.stage(),
                            error.status(),
                        ));

                        "EFI CHAINLOAD FAILED"
                    }
                };

                console::clear();
            }
        }
    }
}
