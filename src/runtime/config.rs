use uefi::Status;

use crate::boot::{
    BootConfig, BootManager, StorageManager, VolumeSelector, config::MAX_CONFIG_SIZE,
};

use super::{
    console,
    error::{RuntimeError, RuntimeResult},
};

const CONFIG_PATH: &str = r"\EFI\SIOS\cfg\config.sios";

pub(super) fn load(storage: &mut StorageManager) -> RuntimeResult<BootManager> {
    let index = storage
        .resolve_volume_for_file(VolumeSelector::SelfVolume, CONFIG_PATH)
        .map_err(|error| RuntimeError::new("Cannot resolve config.sios", error.status()))?;

    let volume = storage
        .volume_mut(index)
        .ok_or_else(|| RuntimeError::new("SIOS volume unavailable", Status::DEVICE_ERROR))?;

    let bytes = volume
        .read_file(CONFIG_PATH, MAX_CONFIG_SIZE)
        .map_err(|error| RuntimeError::new("Cannot read config.sios", error.status()))?;

    let source = core::str::from_utf8(&bytes)
        .map_err(|_| RuntimeError::invalid("config.sios contains invalid UTF-8"))?;

    let config = BootConfig::parse(source).map_err(|error| {
        let (line, column) = error.location(source);

        console::config_error(line, column, error.kind);

        RuntimeError::invalid("Invalid boot configuration").reported()
    })?;

    BootManager::new(config).map_err(|_| RuntimeError::invalid("Cannot initialize boot manager"))
}
