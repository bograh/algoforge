//! Cyclic rotation check: is one sequence a rotation of another?

/// Returns `true` when `b` is a cyclic rotation of `a`, such as `"cdab"` of `"abcd"`.
/// Sequences of different lengths are never rotations. Two empty sequences are.
pub fn is_rotation<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len()
        && (0..a.len()).any(|shift| a.iter().cycle().skip(shift).take(a.len()).eq(b.iter()))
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
}
