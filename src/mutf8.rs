use crate::error::{Result, WinedroidError};

pub(crate) fn decode_mutf8_string(data: &[u8], expected_utf16_size: u32) -> Result<String> {
    let mut code_units = Vec::new();
    let mut offset = 0usize;

    while offset < data.len() {
        let byte = data[offset];

        if byte == 0 {
            return Err(WinedroidError::new(
                "MUTF-8 string contains an unexpected null byte",
            ));
        }

        if byte & 0x80 == 0 {
            code_units.push(u16::from(byte));
            offset += 1;
            continue;
        }

        if byte & 0xe0 == 0xc0 {
            require_range(data, offset, 2, "MUTF-8 two-byte sequence")?;
            let second = data[offset + 1];
            require_mutf8_continuation(second, offset + 1)?;

            let value = (u16::from(byte & 0x1f) << 6) | u16::from(second & 0x3f);
            code_units.push(value);
            offset += 2;
            continue;
        }

        if byte & 0xf0 == 0xe0 {
            require_range(data, offset, 3, "MUTF-8 three-byte sequence")?;
            let second = data[offset + 1];
            let third = data[offset + 2];
            require_mutf8_continuation(second, offset + 1)?;
            require_mutf8_continuation(third, offset + 2)?;

            let value = (u16::from(byte & 0x0f) << 12)
                | (u16::from(second & 0x3f) << 6)
                | u16::from(third & 0x3f);
            code_units.push(value);
            offset += 3;
            continue;
        }

        return Err(WinedroidError::new(format!(
            "MUTF-8 string contains unsupported byte 0x{byte:02x} at offset {offset}"
        )));
    }

    if code_units.len() != expected_utf16_size as usize {
        return Err(WinedroidError::new(format!(
            "MUTF-8 string decoded to {} UTF-16 code unit(s), expected {expected_utf16_size}",
            code_units.len()
        )));
    }

    Ok(String::from_utf16_lossy(&code_units))
}

fn require_range(data: &[u8], offset: usize, length: usize, label: &str) -> Result<()> {
    let end = offset
        .checked_add(length)
        .ok_or_else(|| WinedroidError::new(format!("{label} range overflow")))?;

    if end > data.len() {
        return Err(WinedroidError::new(format!(
            "{label} at offset {offset} extends past the end of the data"
        )));
    }

    Ok(())
}

fn require_mutf8_continuation(byte: u8, offset: usize) -> Result<()> {
    if byte & 0xc0 == 0x80 {
        return Ok(());
    }

    Err(WinedroidError::new(format!(
        "MUTF-8 continuation byte at offset {offset} is invalid"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_mutf8_encoded_null() {
        let value = decode_mutf8_string(&[0xc0, 0x80], 1).expect("string should decode");

        assert_eq!(value, "\0");
    }

    #[test]
    fn decodes_mutf8_surrogate_pair() {
        let value = decode_mutf8_string(&[0xed, 0xa0, 0xbd, 0xed, 0xb8, 0x80], 2)
            .expect("string should decode");

        assert_eq!(value, "😀");
    }

    #[test]
    fn decodes_mutf8_party_popper_recorded_from_nusuk_resources() {
        let value = decode_mutf8_string(
            &[
                b'%', b'1', b'$', b's', b' ', 0xed, 0xa0, 0xbc, 0xed, 0xbe, 0x89,
            ],
            7,
        )
        .expect("string should decode");

        assert_eq!(value, "%1$s 🎉");
    }

    #[test]
    fn decodes_mutf8_lone_surrogate_as_replacement_recorded_from_nusuk_resources() {
        let value = decode_mutf8_string(&[0xed, 0xb4, 0x8a], 1).expect("string should decode");

        assert_eq!(value, "\u{fffd}");
    }
}
