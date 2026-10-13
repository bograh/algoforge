//! Base64 encoding as specified by RFC 4648.
//!
//! Base64 represents binary data with 64 printable ASCII characters, so it can
//! travel through text-only channels such as email bodies, JSON strings and
//! URLs with the caveats noted below. Each group of three input bytes (24
//! bits) becomes four 6-bit values, each looked up in the alphabet. A final
//! group of one or two bytes is padded with `=` so the output is always a
//! multiple of four characters.
//!
//! The encoding is not encryption. It only changes the representation and
//! makes the output about a third longer than the input.
//!
//! [`decode`] is strict about the characters and padding it accepts. It
//! rejects anything outside the standard alphabet, padding in the middle of the
//! input, and a length that is not a multiple of four. It ignores ASCII
//! whitespace, so line-wrapped text decodes correctly. Unused trailing bits in
//! the last group are accepted without checking that they are zero.
//!
//! - Time: O(n) for both directions
//! - Space: O(n) for the output

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes bytes using the standard alphabet with `=` padding.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::base64::encode;
///
/// assert_eq!(encode(b"foobar"), "Zm9vYmFy");
/// assert_eq!(encode(b"fo"), "Zm8=");
/// ```
pub fn encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b1 = chunk.get(1).copied().unwrap_or(0);
        let b2 = chunk.get(2).copied().unwrap_or(0);
        let n = (u32::from(chunk[0]) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        // A group of 1 byte yields 2 characters, 2 bytes yield 3, and 3 bytes yield 4.
        let emitted = chunk.len() + 1;
        for i in 0..4 {
            if i < emitted {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 0x3f) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decodes standard padded Base64, ignoring ASCII whitespace such as line breaks.
/// Returns `None` for invalid input.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::base64::decode;
///
/// assert_eq!(decode("Zm9v\nYmFy").as_deref(), Some(&b"foobar"[..]));
/// assert_eq!(decode("Zm9"), None);
/// ```
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let bytes: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let groups = bytes.len() / 4;
    let mut out = Vec::with_capacity(groups * 3);
    for (i, quad) in bytes.chunks(4).enumerate() {
        let pad = quad.iter().rev().take_while(|&&c| c == b'=').count();
        // Padding may only close the final group, and at most two characters.
        if pad > 2 || (pad > 0 && i + 1 != groups) {
            return None;
        }
        let mut n: u32 = 0;
        for &c in &quad[..4 - pad] {
            n = (n << 6) | u32::from(sextet(c)?);
        }
        n <<= 6 * pad;
        let raw = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&raw[..3 - pad]);
    }
    Some(out)
}

/// Value (0 to 63) of one Base64 character.
fn sextet(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: [(&str, &str); 7] = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];

    #[test]
    fn encodes_rfc_4648_vectors() {
        for (plain, encoded) in VECTORS {
            assert_eq!(encode(plain.as_bytes()), encoded, "input {plain:?}");
        }
    }

    #[test]
    fn decodes_rfc_4648_vectors() {
        for (plain, encoded) in VECTORS {
            assert_eq!(
                decode(encoded).as_deref(),
                Some(plain.as_bytes()),
                "input {encoded:?}"
            );
        }
    }

    #[test]
    fn round_trips_every_byte_value() {
        let data: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&data)), Some(data));
    }

    #[test]
    fn rejects_characters_outside_the_alphabet() {
        assert_eq!(decode("Zm9v!"), None);
        assert_eq!(decode("Zm9-"), None);
    }

    #[test]
    fn rejects_bad_length_and_misplaced_padding() {
        assert_eq!(decode("Zm9"), None);
        assert_eq!(decode("Zg=="), Some(b"f".to_vec()));
        assert_eq!(decode("Z==="), None);
        assert_eq!(decode("ab=c"), None);
        assert_eq!(decode("Zg==Zg=="), None);
    }

    #[test]
    fn decode_skips_line_breaks_and_spaces() {
        assert_eq!(decode("Zm9v\r\nYmFy\n").as_deref(), Some(&b"foobar"[..]));
        assert_eq!(decode("Zg==\n").as_deref(), Some(&b"f"[..]));
    }
}
