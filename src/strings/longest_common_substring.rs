//! Longest common substring of two sequences.

/// Returns a longest contiguous run that appears in both `a` and `b`, taken from
/// `a`. When several runs share the maximum length, the one ending earliest in
/// `a` is returned. Returns an empty slice when nothing is shared.
pub fn longest_common_substring<'a, T: PartialEq>(a: &'a [T], b: &[T]) -> &'a [T] {
    // prev[j] is the length of the common run ending at a[i - 1] and b[j - 1].
    let mut prev = vec![0; b.len() + 1];
    let mut cur = vec![0; b.len() + 1];
    let (mut best_len, mut best_end) = (0, 0);
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            cur[j] = if a[i - 1] == b[j - 1] {
                prev[j - 1] + 1
            } else {
                0
            };
            if cur[j] > best_len {
                best_len = cur[j];
                best_end = i;
            }
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    &a[best_end - best_len..best_end]
}
