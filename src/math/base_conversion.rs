//! Base conversion.
//!
//! Writes a number in any base from 2 to 36 by repeatedly taking remainders and
//! reading them back in reverse order. Parsing runs the other way: each digit
//! multiplies the running total by the base and is added. Digits above 9 use
//! the letters `a` to `z`; parsing accepts either case.
//!
//! Parsing uses checked arithmetic, so an invalid digit or a value above
//! `u64::MAX` yields `None` rather than wrapping or panicking.
//!
//! - Time: O(number of digits)
//! - Space: O(number of digits) for the output string

const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// Writes `n` in `base` (2 to 36), using lowercase letters for digits above 9.
/// # Examples
///
/// ```
/// use algoforge::math::base_conversion::to_base;
///
/// assert_eq!(to_base(255, 16).as_deref(), Some("ff"));
/// assert_eq!(to_base(10, 1), None);
/// ```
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
/// # Examples
///
/// ```
/// use algoforge::math::base_conversion::from_base;
///
/// assert_eq!(from_base("1010", 2), Some(10));
/// assert_eq!(from_base("2", 2), None);
/// ```
pub fn from_base(s: &str, base: u32) -> Option<u64> {
    if !(2..=36).contains(&base) || s.is_empty() {
        return None;
    }
    let mut n = 0u64;
    for c in s.chars() {
        let digit = c.to_digit(base)?;
        n = n
            .checked_mul(u64::from(base))?
            .checked_add(u64::from(digit))?;
    }
    Some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_conversions() {
        assert_eq!(to_base(255, 16).as_deref(), Some("ff"));
        assert_eq!(to_base(10, 2).as_deref(), Some("1010"));
        assert_eq!(to_base(0, 7).as_deref(), Some("0"));
        assert_eq!(to_base(35, 36).as_deref(), Some("z"));
    }

    #[test]
    fn invalid_bases_are_rejected() {
        assert_eq!(to_base(5, 1), None);
        assert_eq!(to_base(5, 37), None);
        assert_eq!(from_base("101", 1), None);
        assert_eq!(from_base("101", 37), None);
    }

    #[test]
    fn parses_known_strings() {
        assert_eq!(from_base("ff", 16), Some(255));
        assert_eq!(from_base("FF", 16), Some(255));
        assert_eq!(from_base("1010", 2), Some(10));
        assert_eq!(from_base("Z", 36), Some(35));
    }

    #[test]
    fn overflow_is_reported_as_none() {
        assert_eq!(from_base("ffffffffffffffff", 16), Some(u64::MAX));
        assert_eq!(from_base("10000000000000000", 16), None);
        assert_eq!(from_base("zzzzzzzzzzzzz", 36), None);
    }

    #[test]
    fn rejects_bad_digits_and_empty_input() {
        assert_eq!(from_base("2", 2), None);
        assert_eq!(from_base("", 10), None);
    }

    #[test]
    fn round_trip_in_every_base() {
        for base in 2..=36 {
            for n in 0..2000 {
                let s = to_base(n, base).unwrap();
                assert_eq!(from_base(&s, base), Some(n), "{n} in base {base}");
            }
        }
    }
}
