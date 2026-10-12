//! Damerau-Levenshtein edit distance (optimal string alignment variant).

/// Returns the minimum number of insertions, deletions, substitutions and
/// adjacent transpositions needed to turn `a` into `b`. Each substring may be
/// edited at most once, so `"ca"` to `"abc"` costs 3.
pub fn distance<T: PartialEq>(_a: &[T], _b: &[T]) -> usize {
    todo!()
}
