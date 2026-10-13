//! Affine cipher over the Latin alphabet.

/// Encrypts letters with `x -> a*x + b (mod 26)`. Returns `None` if `a` is not coprime with 26.
pub fn encrypt(_text: &str, _a: u8, _b: u8) -> Option<String> {
    todo!()
}

/// Reverses [`encrypt`]. Returns `None` if `a` is not coprime with 26.
pub fn decrypt(_text: &str, _a: u8, _b: u8) -> Option<String> {
    todo!()
}

/// Returns the multiplicative inverse of `a` modulo 26, if it exists.
pub fn mod_inverse(_a: u8) -> Option<u32> {
    todo!()
}
