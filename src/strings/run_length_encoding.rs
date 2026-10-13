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
