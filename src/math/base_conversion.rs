//! Base conversion.

const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// Writes `n` in `base` (2 to 36), using lowercase letters for digits above 9.
pub fn to_base(mut n: u64, base: u32) -> Option<String> {
    if !(2..=36).contains(&base) {
        return None;
    }
    if n == 0 {
        return Some("0".to_string());
    }
    let base = u64::from(base);
    let mut digits = Vec::new();
    while n > 0 {
        digits.push(DIGITS[(n % base) as usize]);
        n /= base;
    }
    digits.reverse();
    Some(digits.into_iter().map(char::from).collect())
}

/// Parses `s` as a number in `base` (2 to 36), or returns `None` if it is invalid.
pub fn from_base(s: &str, base: u32) -> Option<u64> {
    if !(2..=36).contains(&base) || s.is_empty() {
        return None;
    }
    let mut n = 0u64;
    for c in s.chars() {
        let digit = c.to_digit(base)?;
        n = n * u64::from(base) + u64::from(digit);
    }
    Some(n)
}
