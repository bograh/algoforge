//! Cyclic rotation check: is one sequence a rotation of another?

/// Returns `true` when `b` is a cyclic rotation of `a`, such as `"cdab"` of `"abcd"`.
/// Sequences of different lengths are never rotations. Two empty sequences are.
pub fn is_rotation<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len()
        && (0..a.len()).any(|shift| a.iter().cycle().skip(shift).take(a.len()).eq(b.iter()))
}
