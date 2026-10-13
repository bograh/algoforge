//! Longest palindromic subsequence.

/// Returns the length of the longest subsequence of `items` that reads the same
/// forwards and backwards.
pub fn longest_palindromic_subsequence<T: PartialEq>(items: &[T]) -> usize {
    let n = items.len();
    // `next` holds the table row for start index i + 1, where entry j is the answer
    // for items[i + 1..=j]. `current` is the row being built for start index i.
    let mut next = vec![0usize; n];
    let mut current = vec![0usize; n];
    for i in (0..n).rev() {
        current[i] = 1;
        for j in i + 1..n {
            current[j] = if items[i] == items[j] {
                next[j - 1] + 2
            } else {
                current[j - 1].max(next[j])
            };
        }
        std::mem::swap(&mut current, &mut next);
    }
    next.last().copied().unwrap_or(0)
}
