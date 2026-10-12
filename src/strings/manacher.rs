//! Manacher's algorithm for the longest palindromic substring.

use std::cmp::min;

/// Returns the longest palindromic contiguous run of `s`. When several have the
/// same length, the leftmost one is returned. Empty input yields an empty slice.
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
