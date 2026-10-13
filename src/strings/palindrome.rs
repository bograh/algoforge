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
