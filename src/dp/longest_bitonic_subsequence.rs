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
}
