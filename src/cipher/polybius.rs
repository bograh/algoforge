//! Polybius square: letters as row and column digit pairs.
//!
//! Polybius, a Greek historian who lived around 200 BCE, described a grid for
//! signalling with torches or knocks. Each letter is placed in a 5x5 square
//! and sent as two numbers: its row, then its column. The square holds 25
//! letters, so `J` shares a cell with `I`. The keyed variant fills the grid with
//! a keyword first, which changes the digits without changing their structure.
//!
//! [`encode`] and [`decode`] use the plain alphabet order. [`encode_keyed`] and
//! [`decode_keyed`] start the grid with the letters of a keyword, with repeats
//! dropped, then append the remaining letters in order.
//!
//! The output is a bare digit string, so the reader must know where each
//! letter starts. [`decode`] reads it in pairs, so an odd length or a digit
//! outside `1` to `5` gives `None`. Non-letters are dropped by [`encode`], which
//! means the output cannot be decoded back to the original punctuation or spaces.
//!
//! - Time: O(n * 25) with the linear search, O(n) with a lookup table
//! - Space: O(n) for the output and a 25-entry grid

const SIDE: usize = 5;

/// Replaces each letter with its row and column (1 to 5) in the standard square.
/// `J` is folded into `I`; other characters are dropped.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::polybius::encode;
///
/// assert_eq!(encode("HELLO"), "2315313134");
/// ```
pub fn encode(text: &str) -> String {
    encode_with(text, &square(""))
}

/// Reverses [`encode`]. Returns `None` for an odd number of digits or a digit outside 1 to 5.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::polybius::decode;
///
/// assert_eq!(decode("2315313134").as_deref(), Some("HELLO"));
/// assert_eq!(decode("231"), None);
/// ```
pub fn decode(digits: &str) -> Option<String> {
    decode_with(digits, &square(""))
}

fn encode_with(text: &str, square: &[char]) -> String {
    let mut out = String::new();
    for c in text.chars().filter_map(normalize) {
        let idx = square
            .iter()
            .position(|&s| s == c)
            .expect("normalized letters are always in the square");
        out.push(char::from(b'1' + (idx / SIDE) as u8));
        out.push(char::from(b'1' + (idx % SIDE) as u8));
    }
    out
}

fn decode_with(digits: &str, square: &[char]) -> Option<String> {
    let bytes = digits.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    bytes
        .chunks_exact(2)
        .map(|pair| {
            let row = digit(pair[0])?;
            let col = digit(pair[1])?;
            Some(square[(row - 1) * SIDE + (col - 1)])
        })
        .collect()
}

/// Row or column number (1 to 5) written as a digit.
fn digit(b: u8) -> Option<usize> {
    match b {
        b'1'..=b'5' => Some(usize::from(b - b'0')),
        _ => None,
    }
}

/// Uppercases an ASCII letter and maps `J` to `I`. Other characters give `None`.
fn normalize(c: char) -> Option<char> {
    match c.to_ascii_uppercase() {
        'J' => Some('I'),
        u @ 'A'..='Z' => Some(u),
        _ => None,
    }
}

/// The 25 letters without `J`, with the key's letters first (repeats dropped).
fn square(key: &str) -> Vec<char> {
    let mut square = Vec::with_capacity(SIDE * SIDE);
    for c in key.chars().chain('A'..='Z').filter_map(normalize) {
        if !square.contains(&c) {
            square.push(c);
        }
    }
    square
}

/// Like [`encode`], but the grid starts with the letters of `key`.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::polybius::encode_keyed;
///
/// assert_eq!(encode_keyed("HELLO", "KEY"), "2512323235");
/// ```
pub fn encode_keyed(text: &str, key: &str) -> String {
    encode_with(text, &square(key))
}

/// Reverses [`encode_keyed`] for the same key.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::polybius::decode_keyed;
///
/// assert_eq!(decode_keyed("2512323235", "KEY").as_deref(), Some("HELLO"));
/// ```
pub fn decode_keyed(digits: &str, key: &str) -> Option<String> {
    decode_with(digits, &square(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_textbook_word() {
        assert_eq!(encode("HELLO"), "2315313134");
    }

    #[test]
    fn decodes_textbook_word() {
        assert_eq!(decode("2315313134").as_deref(), Some("HELLO"));
    }

    #[test]
    fn folds_j_into_i_and_ignores_other_characters() {
        assert_eq!(encode("jump"), encode("IUMP"));
        assert_eq!(encode("a-b c!"), encode("ABC"));
    }

    #[test]
    fn decode_turns_j_positions_into_i() {
        assert_eq!(decode("24").as_deref(), Some("I"));
    }

    #[test]
    fn rejects_odd_length_and_bad_digits() {
        assert_eq!(decode("231"), None);
        assert_eq!(decode("26"), None);
        assert_eq!(decode("0a"), None);
    }

    #[test]
    fn round_trips_letters() {
        let text = "THEQUICKBROWNFOXJUMPSOVERTHELAZYDOG";
        let digits = encode(text);
        assert_eq!(decode(&digits), Some(text.replace('J', "I")));
    }

    #[test]
    fn keyed_grid_changes_the_digits() {
        assert_eq!(encode_keyed("HELLO", "KEY"), "2512323235");
        assert_eq!(decode_keyed("2512323235", "KEY").as_deref(), Some("HELLO"));
        assert_eq!(encode_keyed("Jump", "KEY"), "31513341");
    }

    #[test]
    fn empty_key_matches_plain_grid() {
        assert_eq!(encode_keyed("HELLO", ""), encode("HELLO"));
    }
}
