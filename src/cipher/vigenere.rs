//! Vigenere polyalphabetic cipher.

/// Encrypts `text` by shifting each letter by the next letter of `key`.
/// Returns `None` if `key` contains no ASCII letters.
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    let shifts = key_shifts(key)?;
    let mut out = String::with_capacity(text.len());
    let mut used = 0;
    for c in text.chars() {
        match letter_base(c) {
            Some(base) => {
                let shift = shifts[used % shifts.len()];
                used += 1;
                out.push(char::from(base + (c as u8 - base + shift) % 26));
            }
            None => out.push(c),
        }
    }
    Some(out)
}

/// Letter shifts (0 to 25) for each letter of `key`, or `None` if there are none.
fn key_shifts(key: &str) -> Option<Vec<u8>> {
    let shifts: Vec<u8> = key
        .chars()
        .filter_map(|c| letter_base(c).map(|base| c as u8 - base))
        .collect();
    (!shifts.is_empty()).then_some(shifts)
}

fn letter_base(c: char) -> Option<u8> {
    match c {
        'a'..='z' => Some(b'a'),
        'A'..='Z' => Some(b'A'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_textbook_example() {
        assert_eq!(
            encrypt("ATTACKATDAWN", "LEMON").as_deref(),
            Some("LXFOPVEFRNHR")
        );
    }

    #[test]
    fn preserves_case_and_key_is_case_insensitive() {
        assert_eq!(
            encrypt("Attack at Dawn", "lemon").as_deref(),
            Some("Lxfopv ef Rnhr")
        );
    }

    #[test]
    fn non_letters_do_not_consume_key_letters() {
        let plain = encrypt("ATTACK", "LEMON");
        let spaced = encrypt("ATT ACK!", "LEMON");
        assert_eq!(plain.as_deref(), Some("LXFOPV"));
        assert_eq!(spaced.as_deref(), Some("LXF OPV!"));
    }

    #[test]
    fn key_without_letters_is_rejected() {
        assert_eq!(encrypt("hello", ""), None);
        assert_eq!(encrypt("hello", "123 !"), None);
    }

    #[test]
    fn a_key_of_a_leaves_text_unchanged() {
        assert_eq!(
            encrypt("Hello, World", "a").as_deref(),
            Some("Hello, World")
        );
    }

    #[test]
    fn long_key_wraps_around_correctly() {
        assert_eq!(encrypt("aaaa", "bc").as_deref(), Some("bcbc"));
    }
}
