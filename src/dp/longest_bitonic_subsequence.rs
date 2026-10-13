//! Longest bitonic subsequence.
//!
//! A bitonic subsequence strictly increases up to a peak and then strictly
//! decreases. For every index the table stores the longest rising run ending
//! there and the longest falling run starting there. The best subsequence peaks
//! at the index maximising the sum of the two runs, minus one for the shared peak.
//! Walking the tables back from the peak recovers one optimal subsequence.
//!
//! - Time: O(n^2) for the two quadratic run tables, plus O(n^2) to rebuild the sequence
//! - Space: O(n)

/// Builds the rising and falling run tables for `items`.
///
/// `inc[i]` is the length of the longest strictly increasing subsequence ending at `i`,
/// and `dec[i]` the longest strictly decreasing subsequence starting at `i`.
fn runs<T: Ord>(items: &[T]) -> (Vec<usize>, Vec<usize>) {
    let n = items.len();
    let mut inc = vec![1usize; n];
    for i in 0..n {
        for j in 0..i {
            if items[j] < items[i] {
                inc[i] = inc[i].max(inc[j] + 1);
            }
        }
    }
    let mut dec = vec![1usize; n];
    for i in (0..n).rev() {
        for j in i + 1..n {
            if items[j] < items[i] {
                dec[i] = dec[i].max(dec[j] + 1);
            }
        }
    }
    (inc, dec)
}

/// Returns the length of the longest subsequence that strictly increases and then strictly decreases.
///
/// A single element counts as bitonic, so any non-empty input returns at least 1.
///
/// # Examples
///
/// ```
/// use algoforge::dp::longest_bitonic_subsequence::longest_bitonic_len;
///
/// assert_eq!(longest_bitonic_len(&[1, 2, 5, 4, 3]), 5);
/// assert_eq!(longest_bitonic_len(&[1, 1, 1]), 1);
/// ```
pub fn longest_bitonic_len<T: Ord>(items: &[T]) -> usize {
    let (inc, dec) = runs(items);
    // Every index can be the peak; the two runs share it, so subtract one.
    (0..items.len())
        .map(|i| inc[i] + dec[i] - 1)
        .max()
        .unwrap_or(0)
}

/// Returns one longest bitonic subsequence of `items`, in their original order.
///
/// # Examples
///
/// ```
/// use algoforge::dp::longest_bitonic_subsequence::longest_bitonic;
///
/// let picked: Vec<i32> = longest_bitonic(&[1, 3, 2, 5, 4]).into_iter().copied().collect();
/// assert_eq!(picked, [1, 2, 5, 4]);
/// ```
pub fn longest_bitonic<T: Ord>(items: &[T]) -> Vec<&T> {
    let (inc, dec) = runs(items);
    let Some(peak) = (0..items.len()).max_by_key(|&i| inc[i] + dec[i]) else {
        return Vec::new();
    };
    // Walk left from the peak, each step picking an earlier smaller item one run shorter.
    let mut indices = vec![peak];
    let mut cur = peak;
    while inc[cur] > 1 {
        cur = (0..cur)
            .rev()
            .find(|&j| items[j] < items[cur] && inc[j] + 1 == inc[cur])
            .unwrap_or(cur);
        indices.push(cur);
    }
    indices.reverse();
    // Walk right from the peak the same way, using the falling runs.
    let mut cur = peak;
    while dec[cur] > 1 {
        cur = (cur + 1..items.len())
            .find(|&j| items[j] < items[cur] && dec[j] + 1 == dec[cur])
            .unwrap_or(cur);
        indices.push(cur);
    }
    indices.into_iter().map(|i| &items[i]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tries every subsequence, which is exponential but fine for tiny inputs.
    fn brute(items: &[i32]) -> usize {
        let n = items.len();
        let mut best = 0;
        for mask in 1u32..(1 << n) {
            let picked: Vec<i32> = (0..n)
                .filter(|&i| mask & (1 << i) != 0)
                .map(|i| items[i])
                .collect();
            let peak = (0..picked.len()).max_by_key(|&p| picked[p]).unwrap_or(0);
            let rising = picked[..=peak].windows(2).all(|w| w[0] < w[1]);
            let falling = picked[peak..].windows(2).all(|w| w[0] > w[1]);
            if rising && falling {
                best = best.max(picked.len());
            }
        }
        best
    }

    fn is_bitonic(seq: &[&i32]) -> bool {
        let values: Vec<i32> = seq.iter().map(|v| **v).collect();
        let peak = (0..values.len()).max_by_key(|&p| values[p]).unwrap_or(0);
        values[..=peak].windows(2).all(|w| w[0] < w[1])
            && values[peak..].windows(2).all(|w| w[0] > w[1])
    }

    #[test]
    fn empty_and_single() {
        assert_eq!(longest_bitonic_len::<i32>(&[]), 0);
        assert_eq!(longest_bitonic_len(&[5]), 1);
    }

    #[test]
    fn monotone_inputs_are_bitonic_with_empty_side() {
        assert_eq!(longest_bitonic_len(&[1, 2, 3, 4]), 4);
        assert_eq!(longest_bitonic_len(&[4, 3, 2, 1]), 4);
    }

    #[test]
    fn peak_in_the_middle() {
        assert_eq!(longest_bitonic_len(&[1, 3, 2]), 3);
        assert_eq!(longest_bitonic_len(&[1, 2, 5, 4, 3]), 5);
    }

    #[test]
    fn equal_neighbours_break_a_run() {
        assert_eq!(longest_bitonic_len(&[1, 1, 1]), 1);
        assert_eq!(longest_bitonic_len(&[1, 2, 2, 1]), 3);
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_inputs() {
        let mut state: u64 = 99;
        for len in 0..=8 {
            let items: Vec<i32> = (0..len)
                .map(|_| {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    ((state >> 33) % 6) as i32
                })
                .collect();
            assert_eq!(longest_bitonic_len(&items), brute(&items), "{items:?}");
        }
    }

    #[test]
    fn reconstruction_is_bitonic_and_maximal() {
        let items = [1, 11, 2, 10, 4, 5, 2, 1];
        let seq = longest_bitonic(&items);
        assert_eq!(seq.len(), longest_bitonic_len(&items));
        assert!(is_bitonic(&seq));
        assert!(longest_bitonic::<i32>(&[]).is_empty());
    }
}
