//! Percent-encoding (URL encoding) as described in RFC 3986.
//!
//! Each byte that is not an unreserved character (ASCII letters, digits, `-`, `.`,
//! `_`, `~`) is written as `%` followed by two uppercase hex digits. Decoding reverses
//! this and accepts lowercase hex. `decode_form` also reads `+` as a space, which is
//! the form-encoding convention used for query strings.
//!
//! - Time: O(n) for both directions
//! - Space: O(n) for the output
//! - Errors: a `%` that is not followed by two hex digits makes `decode` return `None`

const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// Reports whether `b` is an unreserved character per RFC 3986.
fn is_unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~')
}

/// Returns the value of a hexadecimal digit, in either case.
fn hex_value(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Percent-encodes `data`, leaving unreserved ASCII bytes as they are.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::percent_encoding::encode;
///
/// assert_eq!(encode(b"a b/c"), "a%20b%2Fc");
/// ```
pub fn encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len());
    for &b in data {
        if is_unreserved(b) {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 0x0F)]));
        }
    }
    out
}

/// Decodes percent-encoded text into bytes. Returns `None` on a malformed escape.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::percent_encoding::decode;
///
/// assert_eq!(decode("a%20b"), Some(b"a b".to_vec()));
/// ```
pub fn decode(text: &str) -> Option<Vec<u8>> {
    decode_with(text, false)
}

/// Decodes `application/x-www-form-urlencoded` text, where `+` also stands for a space.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::percent_encoding::decode_form;
///
/// assert_eq!(decode_form("a+b%21"), Some(b"a b!".to_vec()));
/// ```
pub fn decode_form(text: &str) -> Option<Vec<u8>> {
    decode_with(text, true)
}

fn decode_with(text: &str, plus_is_space: bool) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hi = hex_value(*bytes.get(i + 1)?)?;
                let lo = hex_value(*bytes.get(i + 2)?)?;
                out.push((hi << 4) | lo);
                i += 3;
            }
            b'+' if plus_is_space => {
                out.push(b' ');
                i += 1;
            }
            other => {
                out.push(other);
                i += 1;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_reserved_characters() {
        assert_eq!(encode(b"a b/c?d=e&f"), "a%20b%2Fc%3Fd%3De%26f");
    }

    #[test]
    fn keeps_unreserved_characters() {
        assert_eq!(encode(b"Az09-._~"), "Az09-._~");
        assert_eq!(encode(b""), "");
    }

    #[test]
    fn round_trips_arbitrary_bytes() {
        let data = [0u8, 255, 128, b' ', b'%'];
        let text = encode(&data);
        assert_eq!(text, "%00%FF%80%20%25");
        assert_eq!(decode(&text), Some(data.to_vec()));
    }

    #[test]
    fn decodes_lowercase_hex() {
        assert_eq!(decode("%2f"), Some(vec![b'/']));
    }

    #[test]
    fn form_decoding_treats_plus_as_space() {
        assert_eq!(decode_form("a+b%2Bc"), Some(b"a b+c".to_vec()));
        assert_eq!(decode("a+b"), Some(b"a+b".to_vec()));
    }

    #[test]
    fn rejects_malformed_escapes() {
        assert_eq!(decode("%4"), None);
        assert_eq!(decode("%G1"), None);
        assert_eq!(decode("abc%"), None);
    }
}
