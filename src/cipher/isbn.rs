//! ISBN-10 and ISBN-13 check digit validation.

/// Returns `true` if `isbn` is a valid ISBN-10 or ISBN-13.
///
/// Hyphens and spaces are ignored. The check digit of an ISBN-10 may be `X`,
/// which stands for 10.
pub fn is_valid(isbn: &str) -> bool {
    let cleaned: String = isbn.chars().filter(|&c| c != '-' && c != ' ').collect();
    match cleaned.len() {
        10 => is_valid_isbn10(&cleaned),
        13 => is_valid_isbn13(&cleaned),
        _ => false,
    }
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
}
