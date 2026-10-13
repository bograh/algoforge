//! Percent-encoding.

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
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = hex_value(*bytes.get(i + 1)?)?;
            let lo = hex_value(*bytes.get(i + 2)?)?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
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
    fn rejects_malformed_escapes() {
        assert_eq!(decode("%4"), None);
        assert_eq!(decode("%G1"), None);
        assert_eq!(decode("abc%"), None);
    }
}
