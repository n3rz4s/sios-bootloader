use crate::boot::VolumeSelector;

use super::error::ConfigErrorKind;

pub(super) fn parse_volume(value: &str) -> Result<VolumeSelector, ConfigErrorKind> {
    match value {
        "self" => Ok(VolumeSelector::SelfVolume),

        "auto" => Ok(VolumeSelector::Auto),

        value => {
            let uuid = value
                .strip_prefix("PARTUUID=")
                .ok_or(ConfigErrorKind::InvalidVolume)?;

            Ok(VolumeSelector::PartUuid(parse_partuuid(uuid)?))
        }
    }
}

fn parse_partuuid(value: &str) -> Result<[u8; 16], ConfigErrorKind> {
    if value.len() != 36 {
        return Err(ConfigErrorKind::InvalidPartUuid);
    }

    let mut result = [0u8; 16];

    let mut digit = 0usize;

    for (index, byte) in value.bytes().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return Err(ConfigErrorKind::InvalidPartUuid);
            }

            continue;
        }

        let nibble = match byte {
            b'0'..=b'9' => byte - b'0',

            b'a'..=b'f' => byte - b'a' + 10,

            b'A'..=b'F' => byte - b'A' + 10,

            _ => {
                return Err(ConfigErrorKind::InvalidPartUuid);
            }
        };

        let index = digit / 2;

        result[index] = (result[index] << 4) | nibble;

        digit += 1;
    }

    if digit != 32 || result == [0; 16] {
        return Err(ConfigErrorKind::InvalidPartUuid);
    }

    result[..4].reverse();
    result[4..6].reverse();
    result[6..8].reverse();

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpt_byte_order() {
        let guid = parse_partuuid("00112233-4455-6677-8899-aabbccddeeff").unwrap();

        assert_eq!(
            guid,
            [
                0x33, 0x22, 0x11, 0x00, 0x55, 0x44, 0x77, 0x66, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
                0xee, 0xff,
            ],
        );
    }

    #[test]
    fn reject_null_guid() {
        assert!(parse_partuuid("00000000-0000-0000-0000-000000000000",).is_err());
    }
}
