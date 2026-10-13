//! American Soundex phonetic encoding.
//!
//! Soundex keeps the first letter of a name and encodes the rest as digits that
//! group similar-sounding consonants:
//!
//! - B, F, P, V -> 1; C, G, J, K, Q, S, X, Z -> 2; D, T -> 3; L -> 4; M, N -> 5;
//!   R -> 6
//! - Vowels and Y are coded 0 and separate repeated codes; H and W are skipped
//!   and do not separate them
//! - Adjacent letters with the same code collapse to one digit
//! - The result is padded with zeros or cut to four characters
//!
//! - Time: O(n) for a name of length n
//! - Space: O(1) beyond the output

/// Returns the four-character Soundex code for `name`, or `None` if `name` has
/// no ASCII letters.
///
/// Non-letters are ignored. The first letter is kept, the remaining letters map
/// to digits, adjacent duplicates collapse, and vowels separate duplicates.
///
/// # Examples
///
/// ```
/// use algoforge::strings::soundex::soundex;
///
/// assert_eq!(soundex("Robert").as_deref(), Some("R163"));
/// assert_eq!(soundex("Ashcraft").as_deref(), Some("A261"));
/// ```
pub fn soundex(name: &str) -> Option<String> {
    let mut letters = name
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_uppercase());
    let first = letters.next()?;
    let mut code = String::from(first);
    let mut previous = digit(first).unwrap_or(0);
    for c in letters {
        let Some(d) = digit(c) else {
            continue;
        };
        if d != 0 && d != previous {
            code.push(char::from(b'0' + d));
        }
        previous = d;
        if code.len() == 4 {
            break;
        }
    }
    while code.len() < 4 {
        code.push('0');
    }
    Some(code)
}

/// Returns `true` if `a` and `b` have the same Soundex code.
///
/// Names without letters never match.
pub fn soundex_match(a: &str, b: &str) -> bool {
    let code = soundex(a);
    code.is_some() && code == soundex(b)
}

/// Soundex digit for an uppercase letter: 0 for vowels and Y, `None` for H and W.
fn digit(c: char) -> Option<u8> {
    match c {
        'B' | 'F' | 'P' | 'V' => Some(1),
        'C' | 'G' | 'J' | 'K' | 'Q' | 'S' | 'X' | 'Z' => Some(2),
        'D' | 'T' => Some(3),
        'L' => Some(4),
        'M' | 'N' => Some(5),
        'R' => Some(6),
        'H' | 'W' => None,
        _ => Some(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_test_vectors() {
        assert_eq!(soundex("Robert").as_deref(), Some("R163"));
        assert_eq!(soundex("Rupert").as_deref(), Some("R163"));
        assert_eq!(soundex("Rubin").as_deref(), Some("R150"));
        assert_eq!(soundex("Tymczak").as_deref(), Some("T522"));
        assert_eq!(soundex("Pfister").as_deref(), Some("P236"));
    }

    #[test]
    fn h_and_w_do_not_separate_duplicates() {
        // S and C share code 2 and are joined by H, so they collapse.
        assert_eq!(soundex("Ashcraft").as_deref(), Some("A261"));
    }

    #[test]
    fn short_names_are_padded_with_zeros() {
        assert_eq!(soundex("Lee").as_deref(), Some("L000"));
        assert_eq!(soundex("A").as_deref(), Some("A000"));
    }

    #[test]
    fn non_letters_are_ignored() {
        assert_eq!(soundex("O'Hara").as_deref(), Some("O600"));
    }

    #[test]
    fn names_without_letters_have_no_code() {
        assert_eq!(soundex(""), None);
        assert_eq!(soundex("1234 -"), None);
    }

    #[test]
    fn matching_names_by_code() {
        assert!(soundex_match("Robert", "Rupert"));
        assert!(!soundex_match("Robert", "Rubin"));
        assert!(!soundex_match("", ""));
    }
}
