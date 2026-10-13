//! Affine cipher over the Latin alphabet.
//!
//! Each letter is turned into its index `x` (`a` is 0, `z` is 25). The
//! ciphertext index is `(a * x + b) mod 26`, and the letter at that index is
//! written out. The shift `b` moves the alphabet and the multiplier `a`
//! scrambles its order. The Caesar cipher is the special case `a = 1`.
//!
//! Decryption needs `a` to have a multiplicative inverse modulo 26. That holds
//! exactly when `a` is coprime with 26, so the valid multipliers are 1, 3, 5,
//! 7, 9, 11, 15, 17, 19, 21, 23 and 25. Any other `a` makes the mapping
//! many-to-one, and [`encrypt`] and [`decrypt`] return `None` for it.
//!
//! Case is kept, and digits, punctuation and non-ASCII characters pass through
//! unchanged. The inverse is found with the extended Euclidean algorithm, and
//! the cipher still falls to frequency analysis since each letter always maps
//! to the same letter.
//!
//! - Time: O(n) for the text, plus O(log 26) to find the inverse
//! - Space: O(n) for the output string

/// Encrypts letters with `x -> a*x + b (mod 26)`.
///
/// Returns `None` if `a` is not coprime with 26. `b` is reduced modulo 26.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::affine::encrypt;
///
/// assert_eq!(encrypt("AFFINECIPHER", 5, 8).as_deref(), Some("IHHWVCSWFRCP"));
/// assert_eq!(encrypt("abc", 2, 0), None);
/// ```
pub fn encrypt(text: &str, a: u8, b: u8) -> Option<String> {
    mod_inverse(a)?;
    let (a, b) = (u32::from(a), u32::from(b) % 26);
    Some(map_letters(text, |x| (a * x + b) % 26))
}

/// Reverses [`encrypt`] for the same `a` and `b`.
///
/// Returns `None` if `a` is not coprime with 26.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::affine::decrypt;
///
/// assert_eq!(decrypt("IHHWVCSWFRCP", 5, 8).as_deref(), Some("AFFINECIPHER"));
/// ```
pub fn decrypt(text: &str, a: u8, b: u8) -> Option<String> {
    let inverse = mod_inverse(a)?;
    let b = u32::from(b) % 26;
    Some(map_letters(text, |y| (inverse * (y + 26 - b)) % 26))
}

/// Returns the multiplicative inverse of `a` modulo 26, if it exists.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::affine::mod_inverse;
///
/// assert_eq!(mod_inverse(5), Some(21));
/// assert_eq!(mod_inverse(4), None);
/// ```
pub fn mod_inverse(a: u8) -> Option<u32> {
    let (mut old_r, mut r) = (i64::from(a) % 26, 26i64);
    let (mut old_s, mut s) = (1i64, 0i64);
    // Extended Euclid on (a mod 26, 26) keeps the Bezout coefficient for a.
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    if old_r != 1 {
        return None;
    }
    u32::try_from(old_s.rem_euclid(26)).ok()
}

/// Applies `f` to the index (0 to 25) of each ASCII letter, keeping case.
fn map_letters(text: &str, f: impl Fn(u32) -> u32) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => char::from(b'a' + f(u32::from(c as u8 - b'a')) as u8),
            'A'..='Z' => char::from(b'A' + f(u32::from(c as u8 - b'A')) as u8),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_textbook_vector() {
        assert_eq!(
            encrypt("AFFINECIPHER", 5, 8).as_deref(),
            Some("IHHWVCSWFRCP")
        );
    }

    #[test]
    fn identity_key_changes_nothing() {
        assert_eq!(
            encrypt("Hello, World", 1, 0).as_deref(),
            Some("Hello, World")
        );
    }

    #[test]
    fn rejects_multipliers_not_coprime_with_26() {
        for a in [0u8, 2, 4, 13, 26] {
            assert_eq!(encrypt("abc", a, 3), None, "a = {a}");
            assert_eq!(decrypt("abc", a, 3), None, "a = {a}");
        }
    }

    #[test]
    fn decrypts_textbook_vector() {
        assert_eq!(
            decrypt("IHHWVCSWFRCP", 5, 8).as_deref(),
            Some("AFFINECIPHER")
        );
    }

    #[test]
    fn round_trips_every_valid_multiplier() {
        let message = "The Quick Brown Fox, 2026!";
        for a in (1..26u8).filter(|&a| mod_inverse(a).is_some()) {
            for b in [0u8, 7, 25, 100] {
                let secret = encrypt(message, a, b).unwrap();
                assert_eq!(decrypt(&secret, a, b).as_deref(), Some(message));
            }
        }
    }

    #[test]
    fn inverses_multiply_to_one() {
        assert_eq!(mod_inverse(5), Some(21));
        assert_eq!(mod_inverse(3), Some(9));
        assert_eq!(mod_inverse(2), None);
    }

    #[test]
    fn extended_euclid_agrees_with_search() {
        for a in 0..=255u8 {
            let search = (1..26u32).find(|&x| (u32::from(a) * x) % 26 == 1);
            assert_eq!(mod_inverse(a), search, "a = {a}");
        }
    }
}
