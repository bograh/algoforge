//! Palindrome checks over slices.

/// Returns `true` when `s` reads the same forwards and backwards.
/// The empty slice and single elements are palindromes.
pub fn is_palindrome<T: PartialEq>(s: &[T]) -> bool {
    let (mut left, mut right) = (0, s.len());
    while left + 1 < right {
        right -= 1;
        if s[left] != s[right] {
            return false;
        }
        left += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_single_elements() {
        assert!(is_palindrome::<u8>(&[]));
        assert!(is_palindrome(b"x"));
    }

    #[test]
    fn odd_and_even_length_palindromes() {
        assert!(is_palindrome(b"racecar"));
        assert!(is_palindrome(b"abba"));
    }

    #[test]
    fn detects_non_palindromes() {
        assert!(!is_palindrome(b"ab"));
        assert!(!is_palindrome(b"abca"));
        assert!(!is_palindrome(b"palindrome"));
    }

    #[test]
    fn differs_only_in_the_middle_is_not_enough() {
        assert!(!is_palindrome(b"abXcdcba"));
    }

    #[test]
    fn works_on_generic_elements() {
        assert!(is_palindrome(&[1, 2, 1]));
        assert!(!is_palindrome(&[1, 2, 3]));
    }
}
