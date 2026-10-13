//! Longest bitonic subsequence.

/// Returns the length of the longest subsequence that strictly increases and then strictly decreases.
///
/// A single element counts as bitonic, so any non-empty input returns at least 1.
pub fn longest_bitonic_len<T: Ord>(items: &[T]) -> usize {
    let n = items.len();
    // inc[i] is the length of the longest strictly increasing subsequence ending at i.
    let mut inc = vec![1usize; n];
    for i in 0..n {
        for j in 0..i {
            if items[j] < items[i] {
                inc[i] = inc[i].max(inc[j] + 1);
            }
        }
    }
    // dec[i] is the length of the longest strictly decreasing subsequence starting at i.
    let mut dec = vec![1usize; n];
    for i in (0..n).rev() {
        for j in i + 1..n {
            if items[j] < items[i] {
                dec[i] = dec[i].max(dec[j] + 1);
            }
        }
    }
    // Every index can be the peak; the two runs share it, so subtract one.
    (0..n).map(|i| inc[i] + dec[i] - 1).max().unwrap_or(0)
}
