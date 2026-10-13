//! Run-length encoding of text.
//!
//! Consecutive equal characters are replaced by a count followed by the
//! character. The count comes first so that the character can be any
//! non-digit. Because a digit in the input would be indistinguishable from a
//! count, [`encode`] rejects such input rather than producing an encoding that
//! cannot be decoded.
//!
//! - Encode: O(n) time, O(n) output
//! - Decode: O(n + output) time; a count that overflows `usize` is rejected
//! - Space: O(output) for the result string

/// Splits `input` into maximal runs of equal characters, as `(character, count)`.
pub fn runs(input: &str) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = Vec::new();
    for c in input.chars() {
        match out.last_mut() {
            Some((last, count)) if *last == c => *count += 1,
            _ => out.push((c, 1)),
        }
    }
    out
}

/// Encodes `input` as count-then-character runs, e.g. `"AAAB"` becomes `"3A1B"`.
/// Returns `None` if `input` contains an ASCII digit, which would make the
/// encoding ambiguous.
///
/// # Examples
///
/// ```
/// use algoforge::strings::run_length_encoding::encode;
///
/// assert_eq!(encode("AAAABBBCCDAA").as_deref(), Some("4A3B2C1D2A"));
/// ```
pub fn encode(input: &str) -> Option<String> {
    if input.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(
        runs(input)
            .iter()
            .map(|(c, count)| format!("{count}{c}"))
            .collect(),
    )
}

/// Decodes text produced by [`encode`]. Returns `None` when the input is malformed:
/// a run without a count, a zero count, a count without a character, or a count
/// that overflows `usize`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::run_length_encoding::decode;
///
/// assert_eq!(decode("4A3B").as_deref(), Some("AAAABBB"));
/// assert_eq!(decode("3A2"), None);
/// ```
pub fn decode(encoded: &str) -> Option<String> {
    let mut out = String::new();
    let mut digits = String::new();
    for c in encoded.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        let count: usize = digits.parse().ok()?;
        if count == 0 {
            return None;
        }
        out.extend(std::iter::repeat(c).take(count));
        digits.clear();
    }
    // Trailing digits never got a character to repeat.
    if digits.is_empty() {
        Some(out)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_documented_example() {
        assert_eq!(encode("AAAABBBCCDAA").as_deref(), Some("4A3B2C1D2A"));
        assert_eq!(encode("").as_deref(), Some(""));
        assert_eq!(encode("abc").as_deref(), Some("1a1b1c"));
    }

    #[test]
    fn rejects_input_with_digits() {
        assert_eq!(encode("a1"), None);
    }

    #[test]
    fn decodes_runs() {
        assert_eq!(decode("4A3B").as_deref(), Some("AAAABBB"));
        assert_eq!(decode("12x").map(|s| s.len()), Some(12));
        assert_eq!(decode("").as_deref(), Some(""));
    }

    #[test]
    fn round_trips_text() {
        let text = "wwwwaaadexxxxxxywww";
        let encoded = encode(text).unwrap();
        assert_eq!(decode(&encoded).as_deref(), Some(text));
    }

    #[test]
    fn rejects_malformed_encodings() {
        assert_eq!(decode("A3"), None);
        assert_eq!(decode("0A"), None);
        assert_eq!(decode("3A2"), None);
        assert_eq!(decode("99999999999999999999999A"), None);
    }

    #[test]
    fn runs_group_consecutive_characters() {
        assert_eq!(runs("aab"), [('a', 2), ('b', 1)]);
        assert_eq!(runs(""), []);
    }
}
