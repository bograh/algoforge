//! Luhn (mod 10) checksum validation.
//!
//! The Luhn algorithm detects single-digit typos and most adjacent transpositions
//! in identification numbers such as credit card numbers. Reading the digits from
//! the right, every second digit is doubled (subtracting 9 when the result is
//! above 9), and the total must be a multiple of 10. The check digit is the
//! value that makes the total a multiple of 10.
//!
//! - Time: O(n) for a number of n digits
//! - Space: O(n) for the parsed digits

/// Returns `true` if `number` passes the Luhn check.
///
/// Spaces and dashes are ignored. Any other non-digit character, or an empty
/// number, makes the input invalid.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::luhn::is_valid;
///
/// assert!(is_valid("4111 1111 1111 1111"));
/// assert!(!is_valid("4111 1111 1111 1112"));
/// ```
pub fn is_valid(number: &str) -> bool {
    match parse_digits(number) {
        Some(digits) if !digits.is_empty() => luhn_sum(&digits, 1) % 10 == 0,
        _ => false,
    }
}

/// Returns the Luhn check digit to append to `payload`, or `None` if `payload`
/// is empty or contains anything other than digits, spaces and dashes.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::luhn::{check_digit, is_valid};
///
/// let full = format!("7992739871{}", check_digit("7992739871").unwrap());
/// assert_eq!(full, "79927398713");
/// assert!(is_valid(&full));
/// ```
pub fn check_digit(payload: &str) -> Option<char> {
    let digits = parse_digits(payload)?;
    if digits.is_empty() {
        return None;
    }
    // The check digit will sit at position 0 from the right, so the payload's
    // rightmost digit (position 1 once appended) is the first one doubled.
    let check = (10 - luhn_sum(&digits, 0) % 10) % 10;
    char::from_digit(check, 10)
}

/// Digits of `text`, ignoring spaces and dashes, or `None` on any other character.
fn parse_digits(text: &str) -> Option<Vec<u32>> {
    text.chars()
        .filter(|&c| c != ' ' && c != '-')
        .map(|c| c.to_digit(10))
        .collect()
}

/// Sums `digits` read from the right, doubling each digit whose position from the
/// right has the same parity as `doubled_parity`.
fn luhn_sum(digits: &[u32], doubled_parity: usize) -> u32 {
    digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| {
            if i % 2 == doubled_parity {
                doubled(d)
            } else {
                d
            }
        })
        .sum()
}

/// Doubles a digit and folds the result back into one digit (for example 9
/// becomes 9, because 18 - 9 = 9).
fn doubled(d: u32) -> u32 {
    let x = d * 2;
    if x > 9 {
        x - 9
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_valid_numbers() {
        assert!(is_valid("79927398713"));
        assert!(is_valid("4111111111111111"));
        assert!(is_valid("378282246310005"));
    }

    #[test]
    fn spaces_and_dashes_are_ignored() {
        assert!(is_valid("4111 1111 1111 1111"));
        assert!(is_valid("4111-1111-1111-1111"));
    }

    #[test]
    fn wrong_check_digit_is_invalid() {
        assert!(!is_valid("79927398710"));
        assert!(!is_valid("4111 1111 1111 1112"));
    }

    #[test]
    fn non_digits_and_empty_input_are_invalid() {
        assert!(!is_valid(""));
        assert!(!is_valid("12a4"));
        assert!(!is_valid("   "));
    }

    #[test]
    fn check_digit_completes_a_valid_number() {
        assert_eq!(check_digit("7992739871"), Some('3'));
        assert_eq!(check_digit("7992 7398 71"), Some('3'));
        assert_eq!(check_digit("411111111111111"), Some('1'));
    }

    #[test]
    fn check_digit_rejects_bad_payloads() {
        assert_eq!(check_digit(""), None);
        assert_eq!(check_digit("12a"), None);
    }
}
