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
