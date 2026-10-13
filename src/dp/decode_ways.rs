//! Decode ways.

/// Returns how many ways the digit string `text` can be decoded as letters `A` to `Z`.
///
/// `1` to `9` decode as one letter, and any pair `10` to `26` decodes as one letter.
/// The empty string has one (empty) decoding, and any non-digit makes the count zero.
pub fn count_decodings(text: &str) -> u64 {
    let bytes = text.as_bytes();
    let n = bytes.len();
    // ways[i] is the number of decodings of the first i bytes.
    let mut ways = vec![0u64; n + 1];
    ways[0] = 1;
    for i in 1..=n {
        if digit(bytes[i - 1]).is_some_and(|d| d >= 1) {
            ways[i] += ways[i - 1];
        }
        if i >= 2 && is_two_digit_letter(bytes[i - 2], bytes[i - 1]) {
            ways[i] += ways[i - 2];
        }
    }
    ways[n]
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
        assert_eq!(count_decodings(""), 1);
    }

    #[test]
    fn single_digits() {
        assert_eq!(count_decodings("7"), 1);
        assert_eq!(count_decodings("0"), 0);
    }

    #[test]
    fn pair_can_be_one_or_two_letters() {
        assert_eq!(count_decodings("12"), 2);
    }

    #[test]
    fn classic_example() {
        assert_eq!(count_decodings("226"), 3);
        assert_eq!(count_decodings("11106"), 2);
    }

    #[test]
    fn leading_zero_and_invalid_pairs() {
        assert_eq!(count_decodings("06"), 0);
        assert_eq!(count_decodings("27"), 1);
        assert_eq!(count_decodings("30"), 0);
    }

    #[test]
    fn non_digit_input_has_no_decoding() {
        assert_eq!(count_decodings("1x2"), 0);
    }
}
