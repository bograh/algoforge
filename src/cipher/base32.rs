//! Base32 encoding as specified by RFC 4648.

const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Encodes bytes with the RFC 4648 alphabet (`A-Z`, `2-7`) and `=` padding.
pub fn encode(data: &[u8]) -> String {
    // Number of output characters for a group of 1 to 5 bytes.
    const CHARS_FOR_BYTES: [usize; 6] = [0, 2, 4, 5, 7, 8];
    let mut out = String::with_capacity(data.len().div_ceil(5) * 8);
    for chunk in data.chunks(5) {
        let mut buf = [0u8; 5];
        buf[..chunk.len()].copy_from_slice(chunk);
        let n = buf.iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
        let emitted = CHARS_FOR_BYTES[chunk.len()];
        for i in 0..8 {
            if i < emitted {
                out.push(char::from(ALPHABET[((n >> (35 - 5 * i)) & 0x1f) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decodes padded Base32. Returns `None` for invalid input.
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if bytes.len() % 8 != 0 {
        return None;
    }
    let groups = bytes.len() / 8;
    let mut out = Vec::with_capacity(groups * 5);
    for (i, block) in bytes.chunks(8).enumerate() {
        let data_len = block.iter().take_while(|&&c| c != b'=').count();
        // Only these counts of data characters can come from whole bytes.
        if !matches!(data_len, 2 | 4 | 5 | 7 | 8) {
            return None;
        }
        // Padding may only close the final group.
        if data_len != 8 && i + 1 != groups {
            return None;
        }
        if block[data_len..].iter().any(|&c| c != b'=') {
            return None;
        }
        let mut n: u64 = 0;
        for &c in &block[..data_len] {
            n = (n << 5) | u64::from(sextet(c)?);
        }
        n <<= 5 * (8 - data_len);
        let raw = n.to_be_bytes();
        out.extend_from_slice(&raw[3..3 + data_len * 5 / 8]);
    }
    Some(out)
}

/// Value (0 to 31) of one Base32 character, ignoring ASCII case.
fn sextet(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a'),
        b'2'..=b'7' => Some(c - b'2' + 26),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: [(&str, &str); 7] = [
        ("", ""),
        ("f", "MY======"),
        ("fo", "MZXQ===="),
        ("foo", "MZXW6==="),
        ("foob", "MZXW6YQ="),
        ("fooba", "MZXW6YTB"),
        ("foobar", "MZXW6YTBOI======"),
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
        assert_eq!(decode("MZXW6Y1="), None);
        assert_eq!(decode("MZXW6Y!="), None);
    }

    #[test]
    fn decodes_lowercase_input() {
        assert_eq!(decode("mzxw6ytboi======").as_deref(), Some(&b"foobar"[..]));
    }

    #[test]
    fn rejects_bad_padding_and_lengths() {
        assert_eq!(decode("MZXW6"), None);
        assert_eq!(decode("MZXW6=YQ"), None);
        assert_eq!(decode("MZXW6YQ"), None);
        assert_eq!(decode("MZXQ=A=="), None);
        assert_eq!(decode("MZXW6YQ=MY======"), None);
    }
}
