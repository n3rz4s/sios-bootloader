use alloc::{string::String, vec::Vec};

use crate::boot::{LinuxNativeTarget, StorageManager, StorageVolume};

use crate::runtime::error::{RuntimeError, RuntimeResult};

const MAX_KERNEL_SIZE: usize = 128 * 1024 * 1024;

const MAX_INITRD_SIZE: usize = 512 * 1024 * 1024;

pub(in crate::runtime) struct NativeBootRequest {
    pub(super) kernel: Vec<u8>,

    pub(super) initrd: Vec<u8>,

    pub(super) command_line: String,
}

fn read(volume: &mut StorageVolume, path: &str, limit: usize) -> RuntimeResult<Vec<u8>> {
    let buffer = volume.read_file(path, limit).map_err(|error| {
        crate::boot::x86_64::serial::write_line(format_args!(
            "[NATIVE] {}: {:?}",
            path,
            error.status(),
        ));

        RuntimeError::new("Cannot read boot image", error.status())
    })?;

    if buffer.is_empty() {
        return Err(RuntimeError::invalid("Empty boot image"));
    }

    Ok(buffer)
}

impl NativeBootRequest {
    pub(in crate::runtime) fn load(
        storage: &mut StorageManager,
        target: &LinuxNativeTarget,
    ) -> RuntimeResult<Self> {
        let kernel_path = target.kernel_path().as_str();

        let index = storage
            .resolve_volume_for_file(target.volume_selector(), kernel_path)
            .map_err(|error| RuntimeError::new("Cannot resolve Linux volume", error.status()))?;

        let volume = storage
            .volume_mut(index)
            .ok_or_else(|| RuntimeError::invalid("Invalid Linux volume"))?;

        let kernel = read(volume, kernel_path, MAX_KERNEL_SIZE)?;

        let mut initrd = Vec::new();

        for path in target.initrd_paths() {
            let remaining = MAX_INITRD_SIZE
                .checked_sub(initrd.len())
                .ok_or_else(|| RuntimeError::invalid("Combined initrd too large"))?;

            let part = read(volume, path.as_str(), remaining)?;

            if initrd.is_empty() {
                initrd = part;

                continue;
            }

            initrd
                .try_reserve_exact(part.len())
                .map_err(|_| RuntimeError::allocation("Cannot allocate initrd bundle"))?;

            initrd.extend_from_slice(&part);
        }

        let mut command_line = String::new();

        command_line
            .try_reserve_exact(target.command_line().len())
            .map_err(|_| RuntimeError::allocation("Cannot allocate Linux command line"))?;

        command_line.push_str(target.command_line());

        Ok(Self {
            kernel,
            initrd,
            command_line,
        })
    }
}
