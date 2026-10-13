//! Atbash reversed-alphabet cipher.
//!
//! Atbash is a substitution cipher from the Hebrew scribal tradition. The
//! alphabet is written backwards, so the first letter maps to the last, the
//! second to the second-last, and so on: `A` becomes `Z`, `B` becomes `Y`,
//! and `M` and `N` swap in the middle. Because the mapping is its own mirror,
//! applying it twice restores the original, and the same function both
//! encrypts and decrypts.
//!
//! Case is kept. Digits, punctuation and non-ASCII characters pass through
//! unchanged. Like every monoalphabetic cipher, Atbash falls to frequency
//! analysis, so it is a teaching tool rather than real protection.
//!
//! The mapping is held in two 26-entry tables, one per case, so each character
//! costs a single index.
//!
//! - Time: O(n) in the length of the text
//! - Space: O(n) for the output string

const LOWER: &[u8; 26] = b"zyxwvutsrqponmlkjihgfedcba";
const UPPER: &[u8; 26] = b"ZYXWVUTSRQPONMLKJIHGFEDCBA";

/// Maps each ASCII letter to its mirror in the alphabet (`a` to `z`, `B` to `Y`).
///
/// Applying it twice gives the input back.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::atbash::atbash;
///
/// assert_eq!(atbash("Hello, World!"), "Svool, Dliow!");
/// assert_eq!(atbash(&atbash("round trip")), "round trip");
/// ```
pub fn atbash(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => char::from(LOWER[usize::from(c as u8 - b'a')]),
            'A'..='Z' => char::from(UPPER[usize::from(c as u8 - b'A')]),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_vector() {
        assert_eq!(atbash("Hello, World!"), "Svool, Dliow!");
    }

    #[test]
    fn maps_alphabet_ends() {
        assert_eq!(atbash("abcxyz"), "zyxcba");
        assert_eq!(atbash("ABCXYZ"), "ZYXCBA");
    }

    #[test]
    fn is_its_own_inverse() {
        let text = "The quick brown fox, 42 times!";
        assert_eq!(atbash(&atbash(text)), text);
    }

    #[test]
    fn keeps_digits_and_symbols() {
        assert_eq!(atbash("0123 -_?"), "0123 -_?");
    }

    #[test]
    fn leaves_non_ascii_alone() {
        assert_eq!(atbash("café"), "xzué");
    }

    #[test]
    fn empty_string_stays_empty() {
        assert_eq!(atbash(""), "");
    }

    #[test]
    fn tables_match_the_arithmetic_mapping() {
        for (i, (&lower, &upper)) in LOWER.iter().zip(UPPER.iter()).enumerate() {
            assert_eq!(lower, b'z' - i as u8);
            assert_eq!(upper, b'Z' - i as u8);
        }
    }
}
