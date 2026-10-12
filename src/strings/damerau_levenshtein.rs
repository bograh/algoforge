//! Damerau-Levenshtein edit distance (optimal string alignment variant).

/// Returns the minimum number of insertions, deletions, substitutions and
/// adjacent transpositions needed to turn `a` into `b`. Each substring may be
/// edited at most once, so `"ca"` to `"abc"` costs 3.
pub fn distance<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let substitution = d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(substitution);
            // Adjacent transposition: "ab" -> "ba" costs one edit.
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }
    d[n][m]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_swap_costs_one() {
        assert_eq!(distance(b"ab", b"ba"), 1);
        assert_eq!(distance(b"abcd", b"acbd"), 1);
    }

    #[test]
    fn plain_levenshtein_cases_still_hold() {
        assert_eq!(distance(b"kitten", b"sitting"), 3);
        assert_eq!(distance(b"flaw", b"lawn"), 2);
    }

    #[test]
    fn empty_and_identical_inputs() {
        assert_eq!(distance::<u8>(&[], &[]), 0);
        assert_eq!(distance(b"", b"xyz"), 3);
        assert_eq!(distance(b"same", b"same"), 0);
    }

    #[test]
    fn typo_examples() {
        assert_eq!(distance(b"receive", b"recieve"), 1);
        assert_eq!(distance(b"teh", b"the"), 1);
    }

    #[test]
    fn generic_elements() {
        assert_eq!(distance(&[1, 2, 3, 4], &[2, 1, 3, 4]), 1);
    }
}
