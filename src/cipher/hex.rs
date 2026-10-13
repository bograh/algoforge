//! Hexadecimal encoding of bytes.
//!
//! Hex writes each byte as two digits in base 16: the high nibble first, then
//! the low nibble. It is the common way to display binary values such as
//! hashes, colours and memory dumps, because each byte maps to a fixed pair of
//! printable characters and the text is easy to compare by eye.
//!
//! [`encode`] writes lowercase digits and [`encode_upper`] writes uppercase.
//! [`decode`] accepts both cases and rejects an odd number of characters or any
//! character that is not a hex digit. Hex is an encoding, not encryption.
//!
//! - Time: O(n) for both directions
//! - Space: O(n) for the output

const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Writes each byte as two lowercase hexadecimal digits.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::hex::encode;
///
/// assert_eq!(encode(&[0xde, 0xad, 0xbe, 0xef]), "deadbeef");
/// ```
pub fn encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 2);
    for &b in data {
        out.push(char::from(DIGITS[usize::from(b >> 4)]));
        out.push(char::from(DIGITS[usize::from(b & 0x0f)]));
    }
    out
}

/// Writes each byte as two uppercase hexadecimal digits.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::hex::encode_upper;
///
/// assert_eq!(encode_upper(&[0x0a, 0xff]), "0AFF");
/// ```
pub fn encode_upper(data: &[u8]) -> String {
    encode(data).to_ascii_uppercase()
}

/// Reads hexadecimal text (either case) into bytes.
///
/// Returns `None` for odd lengths or non-hex characters.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::hex::decode;
///
/// assert_eq!(decode("DeAdBeEf"), Some(vec![0xde, 0xad, 0xbe, 0xef]));
/// assert_eq!(decode("abc"), None);
/// ```
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    bytes
        .chunks_exact(2)
        .map(|pair| Some(nibble(pair[0])? << 4 | nibble(pair[1])?))
        .collect()
}

/// Value (0 to 15) of one hexadecimal digit.
fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_known_bytes() {
        assert_eq!(encode(b"\x00\xffAz"), "00ff417a");
        assert_eq!(encode(b""), "");
    }

    #[test]
    fn decodes_known_text() {
        assert_eq!(decode("00ff417a"), Some(vec![0x00, 0xff, 0x41, 0x7a]));
    }

    #[test]
    fn accepts_mixed_case_digits() {
        assert_eq!(decode("DeadBEEF"), Some(vec![0xde, 0xad, 0xbe, 0xef]));
    }

    #[test]
    fn rejects_odd_length_and_non_hex_characters() {
        assert_eq!(decode("abc"), None);
        assert_eq!(decode("zz"), None);
        assert_eq!(decode("0x"), None);
        assert_eq!(decode("a "), None);
    }

    #[test]
    fn encode_upper_uses_capital_letters() {
        assert_eq!(encode_upper(b"\x00\xffAz"), "00FF417A");
        assert_eq!(decode(&encode_upper(b"\xde\xad")), Some(vec![0xde, 0xad]));
    }

    #[test]
    fn round_trips_every_byte_value() {
        let data: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&data)), Some(data));
    }
}
