//! MSD radix sort.
//!
//! Sorts integers from the most significant digit downwards. Each pass distributes
//! the elements into 256 buckets by their current byte (a stable counting pass),
//! then recursively sorts every bucket by the next lower byte. Unlike LSD radix
//! sort, the work depends on how many leading digits the data shares, so
//! clustered inputs can finish after a single pass.
//!
//! Small buckets are handed to insertion sort, since recursion is wasteful when
//! there are only a few elements to order.
//!
//! - Time: O(d * n) worst case for `d = 4` digits, plus the insertion-sort cost of small buckets
//! - Space: O(n) scratch buffer, plus O(d) recursion depth with a 257-entry table per level
//! - Stable: the distribution step is stable, but this sorts plain values so stability is not observable

/// Sorts a slice of `u32` values with most-significant-digit radix sort.
///
/// Buckets with at most `SMALL_CUTOFF` elements are finished with insertion sort,
/// because recursing into tiny buckets costs more than it saves.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::radix_sort_msd::radix_sort_msd;
///
/// let mut v = vec![70_000, 3, 65_536, 255, 256];
/// radix_sort_msd(&mut v);
/// assert_eq!(v, [3, 255, 256, 65_536, 70_000]);
/// ```
pub fn radix_sort_msd(data: &mut [u32]) {
    let mut buf = vec![0u32; data.len()];
    msd_rec(data, &mut buf, 24);
}

const SMALL_CUTOFF: usize = 32;

/// Sorts `data` by the byte at `shift`, then recurses into each bucket on the next byte.
/// `buf` is scratch space of the same length as `data`.
fn msd_rec(data: &mut [u32], buf: &mut [u32], shift: u32) {
    if data.len() <= SMALL_CUTOFF {
        insertion_sort(data);
        return;
    }
    // starts[d] is the first output index for digit d after the prefix sum.
    let mut starts = [0usize; 257];
    for &x in data.iter() {
        starts[((x >> shift) & 0xFF) as usize + 1] += 1;
    }
    let mut acc = 0;
    for s in starts.iter_mut() {
        acc += *s;
        *s = acc;
    }
    let mut next = starts;
    for &x in data.iter() {
        let digit = ((x >> shift) & 0xFF) as usize;
        buf[next[digit]] = x;
        next[digit] += 1;
    }
    data.copy_from_slice(buf);
    if shift == 0 {
        return;
    }
    for w in starts.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        msd_rec(&mut data[lo..hi], &mut buf[lo..hi], shift - 8);
    }
}

/// Insertion sort for small buckets.
fn insertion_sort(data: &mut [u32]) {
    for i in 1..data.len() {
        let mut j = i;
        while j > 0 && data[j - 1] > data[j] {
            data.swap(j - 1, j);
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<u32> = vec![];
        radix_sort_msd(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        radix_sort_msd(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_values_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        radix_sort_msd(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<u32> = (0..50).rev().collect();
        radix_sort_msd(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn handles_extreme_values() {
        let mut v = vec![u32::MAX, 0, 1 << 31, 255, 256, u32::MAX - 1];
        radix_sort_msd(&mut v);
        assert_eq!(v, [0, 255, 256, 1 << 31, u32::MAX - 1, u32::MAX]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x2F5E_8A13_C4B7_9D61;
        let mut v: Vec<u32> = (0..500)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 32) as u32
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        radix_sort_msd(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn large_clustered_input_matches_std() {
        let mut state: u64 = 0x1357_9BDF_2468_ACE0;
        let mut v: Vec<u32> = (0..4000)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                0xABCD_0000 | ((state >> 40) as u32 & 0xFF)
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        radix_sort_msd(&mut v);
        assert_eq!(v, expected);
    }
}
