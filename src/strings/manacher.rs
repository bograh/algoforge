//! Manacher's algorithm for the longest palindromic substring.
//!
//! Every palindrome is described by its centre and radius. Manacher's algorithm
//! keeps the rightmost palindrome found so far, `[l, r]`, and reuses the mirror
//! image of a centre inside it to start each new radius search near its answer.
//! The two radius passes (odd-length and even-length palindromes) each move `r`
//! only forwards, so the total number of character comparisons is linear.
//!
//! - Time: O(n) for all radii and the longest palindrome
//! - Space: O(n) for the two radius arrays
//! - Works on any slice of `T: PartialEq`

use std::cmp::min;

/// Returns the longest palindromic contiguous run of `s`. When several have the
/// same length, the leftmost one is returned. Empty input yields an empty slice.
///
/// # Examples
///
/// ```
/// use algoforge::strings::manacher::longest_palindrome;
///
/// assert_eq!(longest_palindrome(b"forgeeksskeegfor"), b"geeksskeeg");
/// ```
pub fn longest_palindrome<T: PartialEq>(s: &[T]) -> &[T] {
    let n = s.len();
    if n == 0 {
        return s;
    }
    let (odd, even) = radii(s);
    let mut best = (0, 1); // (start, length)
    for i in 0..n {
        let candidates = [(i + 1 - odd[i], 2 * odd[i] - 1), (i - even[i], 2 * even[i])];
        for (start, len) in candidates {
            if len > best.1 || (len == best.1 && start < best.0) {
                best = (start, len);
            }
        }
    }
    &s[best.0..best.0 + best.1]
}

/// Counts the palindromic substrings of `s`. Every occurrence counts, so
/// `"aaa"` has six: three single characters, two `"aa"` and one `"aaa"`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::manacher::count_palindromic_substrings;
///
/// assert_eq!(count_palindromic_substrings(b"abba"), 6);
/// ```
pub fn count_palindromic_substrings<T: PartialEq>(s: &[T]) -> usize {
    let (odd, even) = radii(s);
    odd.iter().sum::<usize>() + even.iter().sum::<usize>()
}

/// Computes Manacher radii. `odd[i]` counts palindromes centred at `i`
/// (lengths `2 * odd[i] - 1`); `even[i]` counts those centred between `i - 1`
/// and `i` (lengths `2 * even[i]`).
fn radii<T: PartialEq>(s: &[T]) -> (Vec<usize>, Vec<usize>) {
    let n = s.len();
    let mut odd = vec![0; n];
    let mut even = vec![0; n];

    // Rightmost palindrome seen so far covers [l, r] (inclusive); empty when r < l.
    let (mut l, mut r): (isize, isize) = (0, -1);
    for i in 0..n {
        let ii = i as isize;
        let mut k = if ii > r {
            1
        } else {
            min(odd[(l + r - ii) as usize], (r - ii + 1) as usize)
        };
        while i + k < n && k <= i && s[i - k] == s[i + k] {
            k += 1;
        }
        odd[i] = k;
        if ii + k as isize - 1 > r {
            l = ii - k as isize + 1;
            r = ii + k as isize - 1;
        }
    }

    let (mut l, mut r): (isize, isize) = (0, -1);
    for i in 0..n {
        let ii = i as isize;
        let mut k = if ii > r {
            0
        } else {
            min(even[(l + r - ii + 1) as usize], (r - ii + 1) as usize)
        };
        while i + k < n && k < i && s[i - k - 1] == s[i + k] {
            k += 1;
        }
        even[i] = k;
        if ii + k as isize - 1 > r {
            l = ii - k as isize;
            r = ii + k as isize - 1;
        }
    }
    (odd, even)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_single_element() {
        assert!(longest_palindrome::<u8>(&[]).is_empty());
        assert_eq!(longest_palindrome(b"x"), b"x");
    }

    #[test]
    fn odd_and_even_centres() {
        assert_eq!(longest_palindrome(b"cbbd"), b"bb");
        assert_eq!(longest_palindrome(b"forgeeksskeegfor"), b"geeksskeeg");
    }

    #[test]
    fn leftmost_wins_on_ties() {
        assert_eq!(longest_palindrome(b"babad"), b"bab");
        assert_eq!(longest_palindrome(b"abc"), b"a");
    }

    #[test]
    fn whole_string_is_palindrome() {
        assert_eq!(longest_palindrome(b"racecar"), b"racecar");
        assert_eq!(longest_palindrome(b"aaaaaa"), b"aaaaaa");
    }

    #[test]
    fn works_on_generic_slices() {
        let v = [1, 2, 3, 2, 1, 9];
        assert_eq!(longest_palindrome(&v), [1, 2, 3, 2, 1]);
    }

    #[test]
    fn counts_every_palindromic_substring() {
        assert_eq!(count_palindromic_substrings(b"aaa"), 6);
        assert_eq!(count_palindromic_substrings(b"abba"), 6);
        assert_eq!(count_palindromic_substrings(b"abc"), 3);
        assert_eq!(count_palindromic_substrings::<u8>(&[]), 0);
    }
}
