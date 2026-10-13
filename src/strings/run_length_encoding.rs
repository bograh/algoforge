//! Run-length encoding of text.

/// Encodes `input` as count-then-character runs, e.g. `"AAAB"` becomes `"3A1B"`.
/// Returns `None` if `input` contains an ASCII digit, which would make the
/// encoding ambiguous.
pub fn encode(input: &str) -> Option<String> {
    if input.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut out = String::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        let mut count = 1usize;
        while chars.next_if_eq(&c).is_some() {
            count += 1;
        }
        out.push_str(&count.to_string());
        out.push(c);
    }
    Some(out)
}

/// Decodes text produced by [`encode`]. Returns `None` when the input is malformed:
/// a run without a count, a zero count, a count without a character, or a count
/// that overflows `usize`.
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
}
