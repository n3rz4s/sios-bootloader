use alloc::vec::Vec;

use uefi::{
    Handle,
    proto::device_path::{DevicePath, media::HardDrive},
};

use super::protocols::open_device_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevicePathPartition {
    partition_number: u32,
    start_lba: u64,
    block_count: u64,

    signature: [u8; 16],
    signature_type: u8,
}

impl DevicePathPartition {
    pub const fn partition_number(&self) -> u32 {
        self.partition_number
    }

    pub const fn start_lba(&self) -> u64 {
        self.start_lba
    }

    pub const fn block_count(&self) -> u64 {
        self.block_count
    }

    pub fn last_lba(&self) -> Option<u64> {
        self.start_lba.checked_add(self.block_count.checked_sub(1)?)
    }

    pub const fn signature_type(&self) -> u8 {
        self.signature_type
    }

    pub const fn signature(&self) -> &[u8; 16] {
        &self.signature
    }

    pub const fn gpt_partition_guid(&self) -> Option<&[u8; 16]> {
        if self.signature_type == 2 {
            Some(&self.signature)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct DevicePathInfo {
    raw_bytes: Vec<u8>,

    partition: Option<DevicePathPartition>,
}

impl DevicePathInfo {
    pub(crate) fn discover(handle: Handle) -> Option<Self> {
        let protocol = open_device_path(handle).ok()?;

        let mut partition = protocol.node_iter().find_map(|node| {
            let hard_drive = <&HardDrive>::try_from(node).ok()?;

            Some(DevicePathPartition {
                partition_number: hard_drive.partition_number(),

                start_lba: hard_drive.partition_start(),

                block_count: hard_drive.partition_size(),

                signature: [0; 16],
                signature_type: 0,
            })
        });

        let mut raw_bytes = Vec::new();

        raw_bytes
            .try_reserve_exact(protocol.as_bytes().len())
            .ok()?;

        raw_bytes.extend_from_slice(protocol.as_bytes());

        if let Some(partition) = partition.as_mut() {
            if let Some((signature, signature_type)) =
                __sios_uefi_find_hard_drive_signature(&raw_bytes)
            {
                partition.signature = signature;
                partition.signature_type = signature_type;
            }
        }

        Some(Self {
            raw_bytes,
            partition,
        })
    }

    pub fn raw_bytes(&self) -> &[u8] {
        &self.raw_bytes
    }

    pub fn as_device_path(&self) -> Option<&DevicePath> {
        <&DevicePath>::try_from(self.raw_bytes.as_slice()).ok()
    }

    pub const fn partition(&self) -> Option<&DevicePathPartition> {
        self.partition.as_ref()
    }

    pub const fn has_partition(&self) -> bool {
        self.partition.is_some()
    }
}

fn __sios_uefi_find_hard_drive_signature(bytes: &[u8]) -> Option<([u8; 16], u8)> {
    let mut offset = 0usize;

    while offset.checked_add(4)? <= bytes.len() {
        let node_type = bytes[offset];
        let node_subtype = bytes[offset + 1];

        let node_length = u16::from_le_bytes([bytes[offset + 2], bytes[offset + 3]]) as usize;

        if node_length < 4 {
            return None;
        }

        let node_end = offset.checked_add(node_length)?;

        if node_end > bytes.len() {
            return None;
        }

        if node_type == 0x04 && node_subtype == 0x01 && node_length >= 42 {
            let signature: [u8; 16] = bytes.get(offset + 24..offset + 40)?.try_into().ok()?;

            let signature_type = bytes[offset + 41];

            return Some((signature, signature_type));
        }

        if node_type == 0x7F {
            break;
        }

        offset = node_end;
    }

    None
}
