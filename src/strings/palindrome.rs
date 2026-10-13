//! Palindrome checks over slices and text.
//!
//! [`is_palindrome`] compares mirrored positions from both ends and stops at the
//! first mismatch. [`is_phrase_palindrome`] first normalises the text by dropping
//! non-alphanumeric characters and lowercasing, then applies the same test.
//!
//! - Time: O(n) for both functions, where n is the input length
//! - Space: O(1) for slices; O(n) for phrases, which collect normalised characters

/// Returns `true` when `s` reads the same forwards and backwards.
/// The empty slice and single elements are palindromes.
///
/// # Examples
///
/// ```
/// use algoforge::strings::palindrome::is_palindrome;
///
/// assert!(is_palindrome(b"racecar"));
/// assert!(!is_palindrome(b"rust"));
/// ```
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

/// Returns `true` when `text` is a palindrome once case and every character that
/// is not alphanumeric are ignored, e.g. `"A man, a plan, a canal: Panama"`.
pub fn is_phrase_palindrome(text: &str) -> bool {
    let normalised: Vec<char> = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    normalised.iter().eq(normalised.iter().rev())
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

    #[test]
    fn phrase_palindromes_ignore_case_and_punctuation() {
        assert!(is_phrase_palindrome("A man, a plan, a canal: Panama"));
        assert!(is_phrase_palindrome("No 'x' in Nixon"));
        assert!(is_phrase_palindrome(""));
        assert!(!is_phrase_palindrome("race a car"));
    }
}
