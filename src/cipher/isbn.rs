//! ISBN-10 and ISBN-13 check digit validation.
//!
//! ISBN-10 numbers have ten characters. Their digits, weighted 10 down to 1,
//! must sum to a multiple of 11, and the last character may be `X` for 10.
//! ISBN-13 numbers have thirteen digits. Their digits, weighted alternately 1
//! and 3, must sum to a multiple of 10. An ISBN-10 converts to an ISBN-13 by
//! prefixing `978`, dropping its old check digit and computing a new one.
//!
//! - Time: O(n) for an ISBN of n characters
//! - Space: O(n) for the cleaned copy

/// Returns `true` if `isbn` is a valid ISBN-10 or ISBN-13.
///
/// Hyphens and spaces are ignored. The check digit of an ISBN-10 may be `X`,
/// which stands for 10.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::isbn::is_valid;
///
/// assert!(is_valid("978-0-306-40615-7"));
/// assert!(is_valid("0-8044-2957-X"));
/// assert!(!is_valid("0-306-40615-3"));
/// ```
pub fn is_valid(isbn: &str) -> bool {
    let cleaned: String = isbn.chars().filter(|&c| c != '-' && c != ' ').collect();
    match cleaned.len() {
        10 => is_valid_isbn10(&cleaned),
        13 => is_valid_isbn13(&cleaned),
        _ => false,
    }
}

/// Converts a valid ISBN-10 to an ISBN-13 without hyphens.
///
/// The ISBN-13 is `978` followed by the first nine ISBN-10 digits and a new
/// check digit. Returns `None` if `isbn10` is not a valid ISBN-10.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::isbn::to_isbn13;
///
/// assert_eq!(to_isbn13("0-306-40615-2").as_deref(), Some("9780306406157"));
/// ```
pub fn to_isbn13(isbn10: &str) -> Option<String> {
    let cleaned: String = isbn10.chars().filter(|&c| c != '-' && c != ' ').collect();
    if cleaned.len() != 10 || !is_valid_isbn10(&cleaned) {
        return None;
    }
    let body = format!("978{}", &cleaned[..9]);
    let sum: u32 = body
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let weight = if i % 2 == 0 { 1 } else { 3 };
            c.to_digit(10).unwrap_or(0) * weight
        })
        .sum();
    let check = (10 - sum % 10) % 10;
    Some(format!("{body}{check}"))
}

/// Checks that the sum of digits weighted 10 down to 1 is a multiple of 11.
fn is_valid_isbn10(s: &str) -> bool {
    let mut sum = 0;
    for (i, c) in s.chars().enumerate() {
        let value = if i == 9 && c == 'X' {
            10
        } else {
            match c.to_digit(10) {
                Some(d) => d,
                None => return false,
            }
        };
        sum += value * (10 - i as u32);
    }
    sum % 11 == 0
}

/// Checks that the alternating (1, 3) weighted digit sum is a multiple of 10.
fn is_valid_isbn13(s: &str) -> bool {
    let mut sum = 0;
    for (i, c) in s.chars().enumerate() {
        let Some(d) = c.to_digit(10) else {
            return false;
        };
        sum += if i % 2 == 0 { d } else { 3 * d };
    }
    sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_isbn10_values() {
        assert!(is_valid("0-306-40615-2"));
        assert!(is_valid("0-8044-2957-X"));
    }

    #[test]
    fn valid_isbn13_values() {
        assert!(is_valid("978-0-306-40615-7"));
        assert!(is_valid("9780306406157"));
        assert!(is_valid("978-3-16-148410-0"));
    }

    #[test]
    fn wrong_check_digit_is_invalid() {
        assert!(!is_valid("0-306-40615-3"));
        assert!(!is_valid("9780306406158"));
    }

    #[test]
    fn malformed_input_is_invalid() {
        assert!(!is_valid("123"));
        assert!(!is_valid("0-30X-40615-2"));
        assert!(!is_valid(""));
    }

    #[test]
    fn converts_isbn10_to_isbn13() {
        assert_eq!(to_isbn13("0-306-40615-2").as_deref(), Some("9780306406157"));
        assert_eq!(to_isbn13("0-8044-2957-X").as_deref(), Some("9780804429573"));
    }

    #[test]
    fn conversion_rejects_invalid_input() {
        assert_eq!(to_isbn13("0-306-40615-3"), None);
        assert_eq!(to_isbn13("9780306406157"), None);
    }

    #[test]
    fn converted_numbers_are_valid_isbn13() {
        let converted = to_isbn13("0-306-40615-2").unwrap();
        assert!(is_valid(&converted));
    }
}
