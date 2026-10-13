//! Affine cipher over the Latin alphabet.

/// Encrypts letters with `x -> a*x + b (mod 26)`. Returns `None` if `a` is not coprime with 26.
pub fn encrypt(text: &str, a: u8, b: u8) -> Option<String> {
    mod_inverse(a)?;
    let (a, b) = (u32::from(a), u32::from(b) % 26);
    Some(map_letters(text, |x| (a * x + b) % 26))
}

/// Reverses [`encrypt`]. Returns `None` if `a` is not coprime with 26.
pub fn decrypt(text: &str, a: u8, b: u8) -> Option<String> {
    let inverse = mod_inverse(a)?;
    let b = u32::from(b) % 26;
    Some(map_letters(text, |y| (inverse * (y + 26 - b)) % 26))
}

/// Returns the multiplicative inverse of `a` modulo 26, if it exists.
pub fn mod_inverse(a: u8) -> Option<u32> {
    (1..26u32).find(|&x| (u32::from(a) * x) % 26 == 1)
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
