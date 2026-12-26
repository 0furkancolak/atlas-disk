//! Turns names into bytes and back without losing what is not valid Unicode.

use std::ffi::{OsStr, OsString};

pub fn to_bytes(text: &OsStr) -> &[u8] {
    text.as_encoded_bytes()
}

/// Unix allows any bytes in a name.
#[cfg(unix)]
pub fn from_bytes(bytes: &[u8]) -> Option<OsString> {
    use std::os::unix::ffi::OsStringExt;

    Some(OsString::from_vec(bytes.to_vec()))
}

/// Names on Windows are UTF-16, in which half of a character pair may stand alone. The bytes hold
/// such a half in the three bytes that UTF-8 reserves for it. Nothing for any other invalid byte.
#[cfg(windows)]
pub fn from_bytes(bytes: &[u8]) -> Option<OsString> {
    use std::os::windows::ffi::OsStringExt;

    let mut units: Vec<u16> = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while !rest.is_empty() {
        let valid_length = match str::from_utf8(rest) {
            Ok(text) => text.len(),
            Err(error) => error.valid_up_to(),
        };
        let (valid, invalid) = rest.split_at(valid_length);
        units.extend(str::from_utf8(valid).ok()?.encode_utf16());
        rest = match invalid {
            [] => invalid,
            [0xED, middle @ 0xA0..=0xBF, last @ 0x80..=0xBF, after @ ..] => {
                units.push(0xD000 | (u16::from(middle & 0x3F) << 6) | u16::from(last & 0x3F));
                after
            }
            _ => return None,
        };
    }
    Some(OsString::from_wide(&units))
}
