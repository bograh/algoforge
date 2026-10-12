//! Levenshtein edit distance.
//!
//! Let `D[i][j]` be the distance between the first `i` elements of `a` and the
//! first `j` elements of `b`. Each cell depends only on its upper, left and
//! upper-left neighbours: a deletion, an insertion, or a substitution (free when
//! the elements match). Only the previous row is kept, so memory is linear in the
//! shorter input.
//!
//! - Time: O(n * m)
//! - Space: O(min(n, m))
//! - Generic over `T: PartialEq`, so it works on bytes, chars or any slice

/// Returns the minimum number of single-element insertions, deletions and
/// substitutions needed to turn `a` into `b`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::levenshtein::distance;
///
/// assert_eq!(distance(b"kitten", b"sitting"), 3);
/// ```
pub fn distance<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    // Keep the shorter sequence in the row so the buffers stay small.
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let mut prev: Vec<usize> = (0..=short.len()).collect();
    let mut cur = vec![0; short.len() + 1];
    for (i, long_item) in long.iter().enumerate() {
        cur[0] = i + 1;
        for (j, short_item) in short.iter().enumerate() {
            let substitution = prev[j] + usize::from(long_item != short_item);
            let deletion = prev[j + 1] + 1;
            let insertion = cur[j] + 1;
            cur[j + 1] = substitution.min(deletion).min(insertion);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[short.len()]
}

/// Returns the edit distance if it is at most `max`, and `None` otherwise.
///
/// Stops as soon as every cell of a row exceeds `max`, since later rows can only
/// be larger, so far-apart inputs are rejected cheaply.
pub fn distance_within<T: PartialEq>(a: &[T], b: &[T], max: usize) -> Option<usize> {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if long.len() - short.len() > max {
        return None;
    }
    let mut prev: Vec<usize> = (0..=short.len()).collect();
    let mut cur = vec![0; short.len() + 1];
    for (i, long_item) in long.iter().enumerate() {
        cur[0] = i + 1;
        for (j, short_item) in short.iter().enumerate() {
            let substitution = prev[j] + usize::from(long_item != short_item);
            let deletion = prev[j + 1] + 1;
            let insertion = cur[j] + 1;
            cur[j + 1] = substitution.min(deletion).min(insertion);
        }
        if cur.iter().all(|&d| d > max) {
            return None;
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    let d = prev[short.len()];
    (d <= max).then_some(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_examples() {
        assert_eq!(distance(b"kitten", b"sitting"), 3);
        assert_eq!(distance(b"flaw", b"lawn"), 2);
        assert_eq!(distance(b"intention", b"execution"), 5);
    }

    #[test]
    fn empty_sides() {
        assert_eq!(distance::<u8>(&[], &[]), 0);
        assert_eq!(distance(b"", b"abc"), 3);
        assert_eq!(distance(b"abc", b""), 3);
    }

    #[test]
    fn identical_inputs_cost_nothing() {
        assert_eq!(distance(b"same", b"same"), 0);
    }

    #[test]
    fn symmetric_in_its_arguments() {
        assert_eq!(
            distance(b"saturday", b"sunday"),
            distance(b"sunday", b"saturday")
        );
        assert_eq!(distance(b"saturday", b"sunday"), 3);
    }

    #[test]
    fn works_on_generic_elements() {
        assert_eq!(distance(&[1, 2, 3], &[1, 3]), 1);
        assert_eq!(distance(&[1, 2, 3], &[4, 5, 6]), 3);
    }

    #[test]
    fn distance_within_respects_bound() {
        assert_eq!(distance_within(b"kitten", b"sitting", 3), Some(3));
        assert_eq!(distance_within(b"kitten", b"sitting", 2), None);
        assert_eq!(distance_within(b"", b"", 0), Some(0));
    }

    #[test]
    fn distance_within_rejects_length_gap_early() {
        assert_eq!(distance_within(b"a", b"abcdef", 2), None);
        assert_eq!(distance_within(b"a", b"abcdef", 5), Some(5));
    }
}
