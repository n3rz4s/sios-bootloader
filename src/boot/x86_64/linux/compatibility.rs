use super::{
    BootProtocolVersion, KernelImageError, LinuxImageKind, SetupHeader,
    protocol::{MIN_NATIVE_X86_64_PROTOCOL, SETUP_HEADER_MAX_SIZE},
};

pub const LAST_KNOWN_PROTOCOL: u16 = 0x020F;

const PROTOCOL_2_13: u16 = 0x020D;

const PROTOCOL_2_14: u16 = 0x020E;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolCompatibility {
    Legacy,

    Supported,

    Extended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KernelCapabilities {
    pub version: BootProtocolVersion,

    pub compatibility: ProtocolCompatibility,

    pub kernel_64bit: bool,

    pub relocatable: bool,

    pub above_4g: bool,

    pub five_level_paging: bool,

    pub kernel_info: bool,
}

impl BootProtocolVersion {
    pub const fn effective_raw(self) -> u16 {
        match self.raw() {
            PROTOCOL_2_14 => PROTOCOL_2_13,

            version => version,
        }
    }

    pub const fn compatibility(self) -> ProtocolCompatibility {
        let version = self.effective_raw();

        if version < MIN_NATIVE_X86_64_PROTOCOL {
            ProtocolCompatibility::Legacy
        } else if version <= LAST_KNOWN_PROTOCOL {
            ProtocolCompatibility::Supported
        } else {
            ProtocolCompatibility::Extended
        }
    }

    pub const fn supports_native_x86_64_protocol(self) -> bool {
        self.effective_raw() >= MIN_NATIVE_X86_64_PROTOCOL
    }
}

impl KernelCapabilities {
    pub fn from_header(header: &SetupHeader) -> Self {
        let version = header.protocol_version();

        Self {
            version,

            compatibility: version.compatibility(),

            kernel_64bit: header.supports_64bit(),

            relocatable: header.is_relocatable().unwrap_or(false),

            above_4g: header.supports_above_4g(),

            five_level_paging: header.supports_five_level_paging(),

            kernel_info: header
                .kernel_info_offset()
                .is_some_and(|offset| offset != 0),
        }
    }

    pub const fn is_extended(&self) -> bool {
        matches!(self.compatibility, ProtocolCompatibility::Extended)
    }
}

pub fn __sios_x86_64_validate_compatibility(
    header: &SetupHeader,
) -> Result<KernelCapabilities, KernelImageError> {
    let capabilities = KernelCapabilities::from_header(header);

    if header.image_kind() != LinuxImageKind::BzImage {
        return Err(KernelImageError::NotBzImage);
    }

    if !capabilities.version.supports_native_x86_64_protocol() {
        return Err(KernelImageError::UnsupportedProtocol);
    }

    if header.header_length() > SETUP_HEADER_MAX_SIZE {
        return Err(KernelImageError::InvalidHeaderLength);
    }

    if header.xload_flags().is_none() {
        return Err(KernelImageError::MissingRequiredField);
    }

    if !capabilities.kernel_64bit {
        return Err(KernelImageError::Not64BitKernel);
    }

    let protected_size = header
        .syssize_bytes()
        .filter(|size| *size != 0)
        .ok_or(KernelImageError::MissingRequiredField)?;

    let init_size = header
        .init_size()
        .filter(|size| *size != 0)
        .ok_or(KernelImageError::MissingRequiredField)?;

    if u64::from(init_size) < protected_size {
        return Err(KernelImageError::InvalidKernelSize);
    }

    if header.is_relocatable().is_none() {
        return Err(KernelImageError::MissingRequiredField);
    }

    if capabilities.relocatable {
        let alignment = header
            .kernel_alignment()
            .ok_or(KernelImageError::MissingRequiredField)?;

        if alignment == 0 || !alignment.is_power_of_two() {
            return Err(KernelImageError::InvalidKernelAlignment);
        }
    }

    Ok(capabilities)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_protocol() {
        let version = BootProtocolVersion::from_raw(0x020B);

        assert_eq!(version.compatibility(), ProtocolCompatibility::Legacy,);

        assert!(!version.supports_native_x86_64_protocol());
    }

    #[test]
    fn supported_protocols() {
        for raw in 0x020C..=0x020F {
            let version = BootProtocolVersion::from_raw(raw);

            assert!(version.supports_native_x86_64_protocol());
        }
    }

    #[test]
    fn protocol_214_uses_213_semantics() {
        let version = BootProtocolVersion::from_raw(0x020E);

        assert_eq!(version.raw(), 0x020E);

        assert_eq!(version.effective_raw(), 0x020D,);
    }

    #[test]
    fn future_protocol_is_not_rejected_by_version() {
        let version = BootProtocolVersion::from_raw(0x0210);

        assert_eq!(version.compatibility(), ProtocolCompatibility::Extended,);

        assert!(version.supports_native_x86_64_protocol());
    }
}
