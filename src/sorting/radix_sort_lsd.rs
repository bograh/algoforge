//! LSD radix sort.
//!
//! Sorts integers one digit at a time, starting from the least significant digit.
//! Here a digit is one byte, so a `u32` takes four passes. Each pass is a stable
//! counting sort on that byte, so the order established by earlier passes is
//! kept for equal digits. After the final pass, the whole array is ordered.
//!
//! The implementation keeps a single scratch buffer of the same length and skips
//! any pass where every element has the same digit, because that pass cannot
//! change the order.
//!
//! - Time: O(d * (n + 256)) where d = 4 digit passes for `u32`
//! - Space: O(n) for the scratch buffer
//! - Stable: yes, each pass is stable

/// Sorts a slice of `u32` values with least-significant-digit radix sort.
///
/// A digit pass is skipped when every element shares the same byte at that
/// position, since such a pass cannot change the order.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::radix_sort_lsd::radix_sort_lsd;
///
/// let mut v = vec![70_000, 3, 65_536, 255, 256];
/// radix_sort_lsd(&mut v);
/// assert_eq!(v, [3, 255, 256, 65_536, 70_000]);
/// ```
pub fn radix_sort_lsd(data: &mut [u32]) {
    let n = data.len();
    let mut buf = vec![0u32; n];
    for shift in (0..u32::BITS).step_by(8) {
        let mut counts = [0usize; 256];
        for &x in data.iter() {
            counts[((x >> shift) & 0xFF) as usize] += 1;
        }
        if counts.contains(&n) {
            continue;
        }
        let mut total = 0;
        for c in counts.iter_mut() {
            let k = *c;
            *c = total;
            total += k;
        }
        for &x in data.iter() {
            let digit = ((x >> shift) & 0xFF) as usize;
            buf[counts[digit]] = x;
            counts[digit] += 1;
        }
        data.copy_from_slice(&buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<u32> = vec![];
        radix_sort_lsd(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        radix_sort_lsd(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_values_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        radix_sort_lsd(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<u32> = (0..50).rev().collect();
        radix_sort_lsd(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn handles_extreme_values() {
        let mut v = vec![u32::MAX, 0, 1 << 31, 255, 256, u32::MAX - 1];
        radix_sort_lsd(&mut v);
        assert_eq!(v, [0, 255, 256, 1 << 31, u32::MAX - 1, u32::MAX]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x94D0_49BB_1331_11EB;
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
        radix_sort_lsd(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn small_values_skip_high_digit_passes() {
        let mut v: Vec<u32> = (0..300).rev().map(|x| x % 256).collect();
        let mut expected = v.clone();
        expected.sort();
        radix_sort_lsd(&mut v);
        assert_eq!(v, expected);
    }
}
