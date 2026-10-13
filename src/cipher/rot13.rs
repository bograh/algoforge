//! ROT13 letter rotation.

/// Rotates each ASCII letter by 13 places. Applying it twice gives the input back.
pub fn rot13(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => char::from((c as u8 - b'a' + 13) % 26 + b'a'),
            'A'..='Z' => char::from((c as u8 - b'A' + 13) % 26 + b'A'),
            _ => c,
        })
        .collect()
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
}
