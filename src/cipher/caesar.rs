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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_known_vector() {
        assert_eq!(encrypt("Hello, World!", 3), "Khoor, Zruog!");
    }

    #[test]
    fn preserves_case_and_non_letters() {
        assert_eq!(encrypt("abc XYZ 123 ?!", 1), "bcd YZA 123 ?!");
    }

    #[test]
    fn wraps_around_the_alphabet() {
        assert_eq!(encrypt("xyz", 3), "abc");
        assert_eq!(decrypt("abc", 3), "xyz");
    }

    #[test]
    fn shift_is_taken_modulo_26() {
        assert_eq!(encrypt("abc", 26), "abc");
        assert_eq!(encrypt("abc", 29), "def");
        assert_eq!(encrypt("abc", 255), encrypt("abc", 255 % 26));
    }

    #[test]
    fn decrypt_inverts_encrypt() {
        let message = "The quick brown fox jumps over the lazy dog.";
        for shift in 0..=255u8 {
            assert_eq!(decrypt(&encrypt(message, shift), shift), message);
        }
    }

    #[test]
    fn leaves_non_ascii_untouched() {
        assert_eq!(encrypt("héllo", 1), "iémmp");
    }
}
