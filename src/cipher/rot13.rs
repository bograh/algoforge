//! ROT13 letter rotation.
//!
//! ROT13 rotates each ASCII letter by 13 places in a 26 letter alphabet. Since
//! `13 + 13 = 26`, the rotation is its own inverse: the same function
//! encrypts and decrypts. It is used to hide spoilers and punchlines, not for
//! security, because anyone can apply it again.
//!
//! Only `a` to `z` and `A` to `Z` change. Digits, punctuation and non-ASCII
//! characters pass through. [`rot13`] works on `&str` and returns a new
//! `String`. [`rot13_in_place`] works on bytes and allocates nothing. Both
//! give the same result on ASCII input.
//!
//! - Time: O(n) in the length of the input
//! - Space: O(n) for [`rot13`], O(1) for [`rot13_in_place`]

/// Rotates each ASCII letter by 13 places. Applying it twice gives the input back.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::rot13::rot13;
///
/// assert_eq!(rot13("Hello, World!"), "Uryyb, Jbeyq!");
/// assert_eq!(rot13(&rot13("round trip")), "round trip");
/// ```
pub fn rot13(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => char::from((c as u8 - b'a' + 13) % 26 + b'a'),
            'A'..='Z' => char::from((c as u8 - b'A' + 13) % 26 + b'A'),
            _ => c,
        })
        .collect()
}

/// Applies ROT13 to ASCII letters in `bytes` without allocating.
///
/// Bytes outside `a-z` and `A-Z` are left unchanged, so UTF-8 sequences
/// survive intact.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::rot13::rot13_in_place;
///
/// let mut buf = *b"Uryyb";
/// rot13_in_place(&mut buf);
/// assert_eq!(&buf, b"Hello");
/// ```
pub fn rot13_in_place(bytes: &mut [u8]) {
    for b in bytes.iter_mut() {
        *b = match *b {
            b'a'..=b'z' => (*b - b'a' + 13) % 26 + b'a',
            b'A'..=b'Z' => (*b - b'A' + 13) % 26 + b'A',
            other => other,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_known_vector() {
        assert_eq!(rot13("Hello, World!"), "Uryyb, Jbeyq!");
    }

    #[test]
    fn is_its_own_inverse() {
        let text = "Why did the chicken cross the road? 123";
        assert_eq!(rot13(&rot13(text)), text);
    }

    #[test]
    fn keeps_case_and_wraps() {
        assert_eq!(
            rot13("nopqrstuvwxyzNOPQRSTUVWXYZ"),
            "abcdefghijklmABCDEFGHIJKLM"
        );
    }

    #[test]
    fn leaves_digits_and_symbols_alone() {
        assert_eq!(rot13("0123 +-*/ _"), "0123 +-*/ _");
    }

    #[test]
    fn leaves_non_ascii_alone() {
        assert_eq!(rot13("ñandú"), "ñnaqú");
    }

    #[test]
    fn empty_string_stays_empty() {
        assert_eq!(rot13(""), "");
    }

    #[test]
    fn in_place_matches_string_version() {
        let text = "Pack my box with five dozen liquor jugs! 42";
        let mut bytes = text.as_bytes().to_vec();
        rot13_in_place(&mut bytes);
        assert_eq!(String::from_utf8(bytes).unwrap(), rot13(text));
    }

    #[test]
    fn in_place_twice_restores_bytes() {
        let original = "héllo ROT".as_bytes().to_vec();
        let mut bytes = original.clone();
        rot13_in_place(&mut bytes);
        rot13_in_place(&mut bytes);
        assert_eq!(bytes, original);
    }
}
