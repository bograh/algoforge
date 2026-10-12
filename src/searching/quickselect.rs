//! Quickselect.
//!
//! Quicksort's partition step, applied to only one side at a time. A pivot is
//! chosen and the slice is partitioned around it. If the rank `k` falls in the
//! pivot's final region, the answer is found. Otherwise the search continues in
//! the side that contains `k`.
//!
//! The median-of-three style midpoint pivot works well on typical inputs. Worst
//! cases are possible, which is why `median_of_medians` exists as a guaranteed
//! linear alternative.
//!
//! - Time: O(n) expected, O(n^2) worst case
//! - Space: O(1) (iterative, in place)
use std::cmp::Ordering;

/// Returns the `k`-th smallest element (0-based), reordering `data` in the process.
///
/// Uses a three-way partition, so runs of equal values are placed in one step and
/// all-equal input is handled in linear time.
///
/// # Examples
///
/// ```
/// use algoforge::searching::quickselect::quickselect;
///
/// let mut v = [7, 1, 5, 3, 9];
/// // The median of five values is the element of rank 2.
/// assert_eq!(quickselect(&mut v, 2).copied(), Some(5));
/// ```
pub fn quickselect<T: Ord + Clone>(data: &mut [T], k: usize) -> Option<&T> {
    if k >= data.len() {
        return None;
    }
    // Half-open range [lo, hi) that still contains the k-th smallest element.
    let mut lo = 0;
    let mut hi = data.len();
    while hi - lo > 1 {
        let pivot = data[lo + (hi - lo) / 2].clone();
        // [lo, lt) < pivot, [lt, gt) == pivot, [gt, hi) > pivot.
        let (mut lt, mut i, mut gt) = (lo, lo, hi);
        while i < gt {
            match data[i].cmp(&pivot) {
                Ordering::Less => {
                    data.swap(lt, i);
                    lt += 1;
                    i += 1;
                }
                Ordering::Equal => i += 1,
                Ordering::Greater => {
                    gt -= 1;
                    data.swap(i, gt);
                }
            }
        }
        if k < lt {
            hi = lt;
        } else if k >= gt {
            lo = gt;
        } else {
            break;
        }
    }
    Some(&data[k])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rank_matches_sorted_order() {
        let original = [9, 1, 8, 2, 7, 3, 6, 4, 5, 0];
        let mut sorted = original;
        sorted.sort();
        for (k, expected) in sorted.iter().enumerate() {
            let mut v = original;
            assert_eq!(quickselect(&mut v, k).copied(), Some(*expected), "k = {k}");
        }
    }

    #[test]
    fn out_of_range_rank_returns_none() {
        let mut v = [1, 2, 3];
        assert_eq!(quickselect(&mut v, 3), None);
        let mut empty: Vec<i32> = Vec::new();
        assert_eq!(quickselect(&mut empty, 0), None);
    }

    #[test]
    fn duplicates_are_handled() {
        let mut v = [4, 4, 1, 4, 1, 4];
        assert_eq!(quickselect(&mut v, 0).copied(), Some(1));
        let mut v = [4, 4, 1, 4, 1, 4];
        assert_eq!(quickselect(&mut v, 5).copied(), Some(4));
    }

    #[test]
    fn matches_sort_on_pseudo_random_data() {
        let mut seed: u64 = 5;
        let original: Vec<u32> = (0..120)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                ((seed >> 33) % 50) as u32
            })
            .collect();
        let mut sorted = original.clone();
        sorted.sort();
        for k in (0..original.len()).step_by(7) {
            let mut v = original.clone();
            assert_eq!(quickselect(&mut v, k).copied(), Some(sorted[k]));
        }
    }
    #[test]
    fn all_equal_input_is_fast_and_correct() {
        let mut v = vec![7; 5_000];
        assert_eq!(quickselect(&mut v, 2_500).copied(), Some(7));
    }
}
