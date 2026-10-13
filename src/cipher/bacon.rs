//! Bacon's cipher: letters as five-symbol groups of A and B.
//!
//! Francis Bacon described this scheme in 1605 as a way to hide a message
//! inside a cover text. Each letter becomes five symbols, which are the bits of
//! its alphabet position, and the symbols are then carried by two different
//! typefaces or any other pair of distinguishable marks. This version uses the
//! plain letters `A` and `B` so the output is easy to inspect, and the
//! Baconian steganography is left to the caller.
//!
//! Each letter `A` to `Z` maps to its index 0 to 25 written in five bits, with
//! the most significant bit first. Non-letters are dropped when encoding and
//! case is ignored. Decoding ignores whitespace and accepts lowercase `a` and
//! `b`, so spaced or wrapped output reads back correctly. Any group whose value
//! is above 25 is rejected.
//!
//! - Time: O(n) in the length of the text or code
//! - Space: O(n) for the output

/// Writes each letter as its five-bit index, using `A` for 0 and `B` for 1.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::bacon::encode;
///
/// assert_eq!(encode("HELLO"), "AABBBAABAAABABBABABBABBBA");
/// ```
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 5);
    for c in text.chars() {
        if let Some(index) = letter_index(c) {
            for bit in (0..5).rev() {
                out.push(if (index >> bit) & 1 == 0 { 'A' } else { 'B' });
            }
        }
    }
    out
}

/// Reverses [`encode`]. Whitespace is ignored and `a`/`b` are read as `A`/`B`.
/// Returns `None` for a length that is not a multiple of five, for other symbols,
/// or for a group above `Z`.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::bacon::decode;
///
/// assert_eq!(decode("AABBB AABAA ABABB ABABB ABBBA").as_deref(), Some("HELLO"));
/// assert_eq!(decode("AAAA"), None);
/// ```
pub fn decode(code: &str) -> Option<String> {
    let bytes: Vec<u8> = code.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.len() % 5 != 0 {
        return None;
    }
    bytes
        .chunks_exact(5)
        .map(|group| {
            let mut index = 0u8;
            for &b in group {
                let bit = match b.to_ascii_uppercase() {
                    b'A' => 0,
                    b'B' => 1,
                    _ => return None,
                };
                index = (index << 1) | bit;
            }
            (index < 26).then(|| char::from(b'A' + index))
        })
        .collect()
}

/// Position (0 to 25) of an ASCII letter, ignoring case.
fn letter_index(c: char) -> Option<u8> {
    match c.to_ascii_uppercase() {
        u @ 'A'..='Z' => Some(u as u8 - b'A'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_worked_example() {
        assert_eq!(encode("HELLO"), "AABBBAABAAABABBABABBABBBA");
    }

    #[test]
    fn first_and_last_letters() {
        assert_eq!(encode("a"), "AAAAA");
        assert_eq!(encode("Z"), "BBAAB");
    }

    #[test]
    fn ignores_case_and_non_letters() {
        assert_eq!(encode("Bacon!"), encode("BACON"));
        assert_eq!(encode("1 2 3"), "");
    }

    #[test]
    fn decodes_back_to_uppercase_letters() {
        assert_eq!(
            decode("AABBBAABAAABABBABABBABBBA").as_deref(),
            Some("HELLO")
        );
    }

    #[test]
    fn decode_ignores_spaces_and_case() {
        assert_eq!(
            decode("aabbb aabaa ababb ababb abbba").as_deref(),
            Some("HELLO")
        );
    }

    #[test]
    fn rejects_bad_length_symbols_and_out_of_range_groups() {
        assert_eq!(decode("AABBB AAB"), None);
        assert_eq!(decode("AABBC"), None);
        assert_eq!(decode("BBBBB"), None);
    }

    #[test]
    fn round_trips_the_alphabet() {
        let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        assert_eq!(decode(&encode(alphabet)).as_deref(), Some(alphabet));
    }
}
