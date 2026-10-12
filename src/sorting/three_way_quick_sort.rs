//! Three-way quicksort.
//!
//! A quicksort variant that splits the slice into three blocks instead of two:
//! elements less than the pivot, elements equal to it, and elements greater than
//! it. The equal block is never recursed into, so inputs with many duplicate
//! keys finish in time proportional to the number of distinct keys times n.
//!
//! The partition is the Dijkstra three-way scheme. The pivot is parked at the
//! end of the slice while the loop runs and then moved into the equal block.
//! Partitions shorter than 16 elements use insertion sort.
//!
//! - Time: O(n log n) average, O(n^2) worst case with a poor pivot, O(n log k) for k distinct keys
//! - Space: O(log n) stack
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order using three-way partitioning.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::three_way_quick_sort::three_way_quick_sort;
///
/// let mut v = vec![2, 0, 2, 1, 0];
/// three_way_quick_sort(&mut v);
/// assert_eq!(v, [0, 0, 1, 2, 2]);
/// ```
pub fn three_way_quick_sort<T: Ord>(data: &mut [T]) {
    three_way_quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using three-way quicksort.
///
/// Slices shorter than `INSERTION_CUTOFF` are finished with insertion sort, which
/// has lower constant overhead than partitioning at that size.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::three_way_quick_sort::three_way_quick_sort_by;
///
/// let mut v = vec![1, 3, 3, 2];
/// three_way_quick_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [3, 3, 2, 1]);
/// ```
pub fn three_way_quick_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    three_way_rec(data, &mut compare);
}

const INSERTION_CUTOFF: usize = 16;

/// Recursive worker that shares one comparator across every level of the split.
fn three_way_rec<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    if data.len() < INSERTION_CUTOFF {
        insertion_sort(data, compare);
        return;
    }
    let last = data.len() - 1;
    data.swap(last / 2, last);

    // Invariant: [..lt] < pivot, [lt..i] == pivot, [i..gt] unknown, [gt..last] > pivot.
    // The pivot itself stays at `last` while the loop runs.
    let (mut lt, mut i, mut gt) = (0, 0, last);
    while i < gt {
        match compare(&data[i], &data[last]) {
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
    // Move the pivot into the equal block, then recurse on the two outer blocks.
    data.swap(gt, last);
    let (left, rest) = data.split_at_mut(lt);
    let right = &mut rest[gt - lt + 1..];
    three_way_rec(left, compare);
    three_way_rec(right, compare);
}

/// Plain insertion sort used for small partitions.
fn insertion_sort<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..data.len() {
        let mut j = i;
        while j > 0 && compare(&data[j - 1], &data[j]) == Ordering::Greater {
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
        let mut empty: Vec<i32> = vec![];
        three_way_quick_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        three_way_quick_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        three_way_quick_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        three_way_quick_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        three_way_quick_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn many_equal_keys_are_sorted() {
        let mut v: Vec<u8> = (0..300).map(|i| (i % 3) as u8).collect();
        three_way_quick_sort(&mut v);
        assert!(v.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(v.iter().filter(|&&x| x == 2).count(), 100);
    }

    #[test]
    fn small_and_large_inputs_both_sort() {
        let mut state: u64 = 0x0123_4567_89AB_CDEF;
        for len in [0usize, 1, 5, 15, 16, 17, 200, 1000] {
            let mut v: Vec<u32> = (0..len)
                .map(|_| {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    (state >> 33) as u32 % 50
                })
                .collect();
            let mut expected = v.clone();
            expected.sort();
            three_way_quick_sort(&mut v);
            assert_eq!(v, expected, "length {len}");
        }
    }
}
