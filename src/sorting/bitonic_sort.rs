//! Bitonic sort.
//!
//! A sorting network: a fixed sequence of compare-exchange operations whose
//! positions do not depend on the data, which makes it attractive for parallel
//! hardware and SIMD. The network first builds bitonic sequences (one half
//! ascending, the other descending) in doubling block sizes, then merges each
//! bitonic block into sorted order.
//!
//! The network needs a power-of-two length. Other lengths are padded with `None`
//! sentinels that compare greater than every element, and the padding is removed
//! once sorting finishes. The padding is only a helper, so callers never see it.
//!
//! - Time: O(n log^2 n) comparisons, with O(log^2 n) parallel depth
//! - Space: O(n) for the padded buffer
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order with a bitonic sorting network.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bitonic_sort::bitonic_sort;
///
/// let mut v = vec![10, 4, 7, 1, 9, 2];
/// bitonic_sort(&mut v);
/// assert_eq!(v, [1, 2, 4, 7, 9, 10]);
/// ```
pub fn bitonic_sort<T: Ord + Clone>(data: &mut [T]) {
    bitonic_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bitonic sort.
///
/// The network needs a power-of-two length, so the slice is padded internally
/// with `None` sentinels that sort after every real element. Padding is only
/// added when the length is not already a power of two.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bitonic_sort::bitonic_sort_by;
///
/// let mut v = vec![2, 6, 4];
/// bitonic_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [6, 4, 2]);
/// ```
pub fn bitonic_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let size = n.next_power_of_two();
    // Pad with `None`, which compares greater than every real value, so the padding ends up at the back.
    let mut buf: Vec<Option<T>> = data.iter().cloned().map(Some).collect();
    buf.resize(size, None);

    let mut k = 2;
    while k <= size {
        let mut j = k / 2;
        while j > 0 {
            for i in 0..size {
                let partner = i ^ j;
                if partner > i {
                    // Blocks whose index has bit k clear sort ascending, the others descending.
                    let ascending = i & k == 0;
                    let ordering = compare_padded(&buf[i], &buf[partner], &mut compare);
                    let out_of_order = if ascending {
                        ordering == Ordering::Greater
                    } else {
                        ordering == Ordering::Less
                    };
                    if out_of_order {
                        buf.swap(i, partner);
                    }
                }
            }
            j /= 2;
        }
        k *= 2;
    }

    let sorted: Vec<T> = buf.into_iter().flatten().collect();
    data.clone_from_slice(&sorted);
}

/// Sorts a slice by a key extracted from each element using bitonic sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bitonic_sort::bitonic_sort_by_key;
///
/// let mut v = vec!["ccc", "a", "bb"];
/// bitonic_sort_by_key(&mut v, |s| s.len());
/// assert_eq!(v, ["a", "bb", "ccc"]);
/// ```
pub fn bitonic_sort_by_key<T, K, F>(data: &mut [T], mut key: F)
where
    T: Clone,
    K: Ord,
    F: FnMut(&T) -> K,
{
    bitonic_sort_by(data, |a, b| key(a).cmp(&key(b)));
}

/// Compares two possibly-padded values, treating `None` as larger than any value.
fn compare_padded<T, F>(a: &Option<T>, b: &Option<T>, compare: &mut F) -> Ordering
where
    F: FnMut(&T, &T) -> Ordering,
{
    match (a, b) {
        (Some(x), Some(y)) => compare(x, y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        bitonic_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        bitonic_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        bitonic_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed_power_of_two_and_other_lengths() {
        for len in [2usize, 8, 13, 16, 50] {
            let mut v: Vec<i32> = (0..len as i32).rev().collect();
            bitonic_sort(&mut v);
            assert_eq!(v, (0..len as i32).collect::<Vec<_>>(), "length {len}");
        }
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        bitonic_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x13198A2E_03707344;
        let mut v: Vec<u32> = (0..100)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 90
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        bitonic_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn by_key_orders_by_extracted_key() {
        let mut v = vec!["ccc", "a", "bb"];
        bitonic_sort_by_key(&mut v, |s| s.len());
        assert_eq!(v, ["a", "bb", "ccc"]);
    }
}
