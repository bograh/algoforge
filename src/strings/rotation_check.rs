//! Cyclic rotation check: is one sequence a rotation of another?
//!
//! `b` is a rotation of `a` exactly when `b` occurs inside `a` concatenated with
//! itself, and the length check rules out windows of the wrong size. The search
//! uses the KMP failure table of `b`, so the doubled sequence is scanned once.
//!
//! - Time: O(n) for sequences of length n
//! - Space: O(n) for the failure table of `b`

/// Returns `true` when `b` is a cyclic rotation of `a`, such as `"cdab"` of `"abcd"`.
/// Sequences of different lengths are never rotations. Two empty sequences are.
///
/// # Examples
///
/// ```
/// use algoforge::strings::rotation_check::is_rotation;
///
/// assert!(is_rotation(b"abcd", b"cdab"));
/// assert!(!is_rotation(b"abcd", b"acbd"));
/// ```
pub fn is_rotation<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    if b.is_empty() {
        return true;
    }
    // Every rotation of `a` is a length-n window of `a` followed by `a`, so
    // search for `b` in that doubled sequence with the KMP failure table.
    let table = failure_table(b);
    let mut k = 0;
    for item in a.iter().chain(a.iter()) {
        while k > 0 && *item != b[k] {
            k = table[k - 1];
        }
        if *item == b[k] {
            k += 1;
        }
        if k == b.len() {
            return true;
        }
    }
    false
}

/// For each index, the length of the longest proper prefix of `pattern` that is
/// also a suffix of `pattern[..=index]`.
fn failure_table<T: PartialEq>(pattern: &[T]) -> Vec<usize> {
    let mut table = vec![0; pattern.len()];
    let mut k = 0;
    for i in 1..pattern.len() {
        while k > 0 && pattern[i] != pattern[k] {
            k = table[k - 1];
        }
        if pattern[i] == pattern[k] {
            k += 1;
        }
        table[i] = k;
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_every_cyclic_shift() {
        assert!(is_rotation(b"abcd", b"abcd"));
        assert!(is_rotation(b"abcd", b"bcda"));
        assert!(is_rotation(b"abcd", b"cdab"));
        assert!(is_rotation(b"abcd", b"dabc"));
    }

    #[test]
    fn rejects_permutations_that_are_not_rotations() {
        assert!(!is_rotation(b"abcd", b"acbd"));
        assert!(!is_rotation(b"abcd", b"dcba"));
    }

    #[test]
    fn rejects_different_lengths() {
        assert!(!is_rotation(b"abc", b"abcd"));
        assert!(!is_rotation(b"abcd", b"abc"));
    }

    #[test]
    fn empty_sequences_are_rotations_of_each_other() {
        assert!(is_rotation::<u8>(&[], &[]));
    }

    #[test]
    fn repeated_elements_and_generic_types() {
        assert!(is_rotation(b"aaab", b"abaa"));
        assert!(is_rotation(&[1, 2, 3], &[3, 1, 2]));
        assert!(!is_rotation(&[1, 2, 3], &[1, 3, 3]));
    }

    #[test]
    fn agrees_with_brute_force_on_pseudo_random_pairs() {
        let mut state: u64 = 2024;
        let mut next = move |modulus: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % modulus
        };
        for _ in 0..200 {
            let n = next(6) as usize;
            let a: Vec<u64> = (0..n).map(|_| next(2)).collect();
            let b: Vec<u64> = (0..n).map(|_| next(2)).collect();
            let brute = n == 0 || (0..n).any(|s| a.iter().cycle().skip(s).take(n).eq(b.iter()));
            assert_eq!(is_rotation(&a, &b), brute, "a={a:?} b={b:?}");
        }
    }
}
