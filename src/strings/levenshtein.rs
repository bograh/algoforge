//! Levenshtein edit distance.

/// Returns the minimum number of single-element insertions, deletions and
/// substitutions needed to turn `a` into `b`.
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
}
