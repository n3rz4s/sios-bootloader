use uefi::Status;

use crate::boot::{EfiTarget, StorageManager};

use super::{
    error::{EfiLoadError, EfiLoadResult, EfiLoadStage},
    image::LoadedEfiImage,
    path::build_file_device_path,
};

pub fn chainload(storage: &mut StorageManager, target: &EfiTarget) -> EfiLoadResult<()> {
    let image_path = target.image_path().as_str();

    let volume_index = storage
        .resolve_volume_for_file(
            target.volume_selector(),
            image_path,
        )
        .map_err(|error| {
            EfiLoadError::new(
                EfiLoadStage::ResolveVolume,
                error.status(),
            )
        })?;

    let metadata = storage
        .volume_mut(volume_index)
        .ok_or_else(|| {
            EfiLoadError::new(
                EfiLoadStage::ResolveVolume,
                Status::DEVICE_ERROR,
            )
        })?
        .metadata(image_path)
        .map_err(|error| {
            EfiLoadError::new(
                EfiLoadStage::ResolveVolume,
                error.status(),
            )
        })?;

    if metadata.is_directory() || metadata.size() == 0 {
        return Err(
            EfiLoadError::new(
                EfiLoadStage::ResolveVolume,
                Status::LOAD_ERROR,
            ),
        );
    }

    let volume = storage
        .volumes()
        .get(volume_index)
        .ok_or_else(|| {
            EfiLoadError::new(
                EfiLoadStage::ResolveVolume,
                Status::DEVICE_ERROR,
            )
        })?;

    let device_path = volume
        .device_path()
        .ok_or_else(|| {
            EfiLoadError::new(
                EfiLoadStage::BuildDevicePath,
                Status::NOT_FOUND,
            )
        })?;

    let mut path_buffer = alloc::vec::Vec::new();

    let full_device_path = build_file_device_path(
        device_path,
        image_path,
        &mut path_buffer,
    )?;

    let image = LoadedEfiImage::load(full_device_path)?;

    image.start(target.load_options())
}