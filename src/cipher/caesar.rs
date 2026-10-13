//! Caesar cipher over ASCII letters.

/// Shifts each ASCII letter forward by `shift` positions, wrapping within its case.
pub fn encrypt(text: &str, shift: u8) -> String {
    shift_letters(text, u32::from(shift % 26))
}

/// Reverses [`encrypt`] for the same `shift`.
pub fn decrypt(text: &str, shift: u8) -> String {
    shift_letters(text, (26 - u32::from(shift % 26)) % 26)
}

fn shift_letters(text: &str, shift: u32) -> String {
    text.chars()
        .map(|c| {
            let base = match c {
                'a'..='z' => b'a',
                'A'..='Z' => b'A',
                _ => return c,
            };
            let offset = u32::from(c as u8 - base);
            char::from(base + ((offset + shift) % 26) as u8)
        })
        .collect()
}
