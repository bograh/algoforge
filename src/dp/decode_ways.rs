//! Decode ways.
//!
//! Counts the ways a string of digits maps back to letters, where `1` to `26` are
//! `A` to `Z`. Each position either ends a single-digit letter (if it is not `0`)
//! or closes a two-digit letter together with the digit before it (if the pair is
//! `10` to `26`). That gives a Fibonacci-like recurrence over prefixes.
//!
//! - Time: O(n)
//! - Space: O(1), keeping only the last two prefix counts
/// Returns how many ways the digit string `text` can be decoded as letters `A` to `Z`.
///
/// `1` to `9` decode as one letter, and any pair `10` to `26` decodes as one letter.
/// The empty string has one (empty) decoding, and any non-digit makes the count zero.
///
/// # Examples
///
/// ```
/// use algoforge::dp::decode_ways::count_decodings;
///
/// // "226" is BZ, VF or BBF.
/// assert_eq!(count_decodings("226"), Some(3));
/// assert_eq!(count_decodings("06"), Some(0));
/// ```
///
/// Returns `None` if the count would not fit in a `u64`.
pub fn count_decodings(text: &str) -> Option<u64> {
    // Only the last two prefix counts are needed, so this uses constant space.
    // `prev1` is the count for the prefix before the current byte, `prev2` the one before that.
    let mut prev2 = 0u64;
    let mut prev1 = 1u64;
    for (i, &byte) in text.as_bytes().iter().enumerate() {
        let mut ways = 0u64;
        if digit(byte).is_some_and(|d| d >= 1) {
            ways = prev1;
        }
        if i >= 1 && is_two_digit_letter(text.as_bytes()[i - 1], byte) {
            ways = ways.checked_add(prev2)?;
        }
        prev2 = prev1;
        prev1 = ways;
    }
    Some(prev1)
}

fn digit(byte: u8) -> Option<u32> {
    (byte as char).to_digit(10)
}

fn is_two_digit_letter(first: u8, second: u8) -> bool {
    match (digit(first), digit(second)) {
        (Some(a), Some(b)) => (10..=26).contains(&(a * 10 + b)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string_has_one_decoding() {
        assert_eq!(count_decodings(""), Some(1));
    }

    #[test]
    fn single_digits() {
        assert_eq!(count_decodings("7"), Some(1));
        assert_eq!(count_decodings("0"), Some(0));
    }

    #[test]
    fn pair_can_be_one_or_two_letters() {
        assert_eq!(count_decodings("12"), Some(2));
    }

    #[test]
    fn classic_example() {
        assert_eq!(count_decodings("226"), Some(3));
        assert_eq!(count_decodings("11106"), Some(2));
    }

    #[test]
    fn leading_zero_and_invalid_pairs() {
        assert_eq!(count_decodings("06"), Some(0));
        assert_eq!(count_decodings("27"), Some(1));
        assert_eq!(count_decodings("30"), Some(0));
    }

    #[test]
    fn non_digit_input_has_no_decoding() {
        assert_eq!(count_decodings("1x2"), Some(0));
    }

    #[test]
    fn overflow_is_reported_as_none() {
        // Ones-only strings grow like Fibonacci numbers and pass u64::MAX near length 93.
        assert_eq!(count_decodings(&"1".repeat(40)), Some(165_580_141));
        assert_eq!(count_decodings(&"1".repeat(100)), None);
    }
}
