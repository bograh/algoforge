//! Counting sort.
//!
//! A non-comparison sort for keys drawn from a bounded integer range. It counts how
//! many times each key occurs, turns the counts into starting offsets, and then
//! places every element directly at its final position. Since no comparisons are
//! made, it can beat the O(n log n) bound when the key range is small.
//!
//! [`counting_sort`] sorts plain `u32` values and indexes its buckets from the
//! minimum value, so the cost depends on the spread of the data rather than its
//! magnitude. [`counting_sort_by_key`] works on any element type with an integer
//! key in `0..=max_key`, and keeps equal keys in their original order.
//!
//! - Time: O(n + k), where k is the number of buckets (`max - min + 1` or `max_key + 1`)
//! - Space: O(n + k)
//! - Stable: [`counting_sort_by_key`] is stable; [`counting_sort`] is indistinguishable for plain values

/// Sorts a slice of `u32` values by counting occurrences of each value.
///
/// Counts are indexed from the minimum value rather than from zero, so a slice
/// of large but tightly clustered values needs only `max - min + 1` buckets.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::counting_sort::counting_sort;
///
/// let mut v = vec![3, 1, 2, 1];
/// counting_sort(&mut v);
/// assert_eq!(v, [1, 1, 2, 3]);
/// ```
pub fn counting_sort(data: &mut [u32]) {
    let (Some(&min), Some(&max)) = (data.iter().min(), data.iter().max()) else {
        return;
    };
    let mut counts = vec![0usize; (max - min) as usize + 1];
    for &x in data.iter() {
        counts[(x - min) as usize] += 1;
    }
    let mut i = 0;
    for (offset, &count) in counts.iter().enumerate() {
        let value = min + offset as u32;
        for _ in 0..count {
            data[i] = value;
            i += 1;
        }
    }
}

/// Stably sorts `data` by a key in `0..=max_key`, returning `None` if a key is out of range.
///
/// On `None`, `data` is left unchanged. The function also returns `None` when
/// `max_key` is `usize::MAX`, because the bucket count would overflow.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::counting_sort::counting_sort_by_key;
///
/// let mut v = vec![("pear", 2), ("fig", 0), ("plum", 2)];
/// assert_eq!(counting_sort_by_key(&mut v, 2, |p| p.1), Some(()));
/// assert_eq!(v, [("fig", 0), ("pear", 2), ("plum", 2)]);
/// ```
pub fn counting_sort_by_key<T: Clone, F>(data: &mut [T], max_key: usize, mut key: F) -> Option<()>
where
    F: FnMut(&T) -> usize,
{
    let buckets = max_key.checked_add(1)?;
    let mut keys = Vec::with_capacity(data.len());
    let mut counts = vec![0usize; buckets];
    for item in data.iter() {
        let k = key(item);
        if k > max_key {
            return None;
        }
        counts[k] += 1;
        keys.push(k);
    }
    // Turn counts into the starting output position of each bucket.
    let mut total = 0;
    for c in counts.iter_mut() {
        let n = *c;
        *c = total;
        total += n;
    }
    let mut out = data.to_vec();
    for (item, k) in data.iter().zip(keys) {
        out[counts[k]] = item.clone();
        counts[k] += 1;
    }
    data.clone_from_slice(&out);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<u32> = vec![];
        counting_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        counting_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_values_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        counting_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<u32> = (0..50).rev().collect();
        counting_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn by_key_is_stable() {
        let mut v = vec![("b", 2), ("a", 1), ("c", 2), ("d", 0), ("e", 1)];
        assert_eq!(counting_sort_by_key(&mut v, 2, |p| p.1), Some(()));
        assert_eq!(v, [("d", 0), ("a", 1), ("e", 1), ("b", 2), ("c", 2)]);
    }

    #[test]
    fn by_key_rejects_out_of_range_keys_without_touching_data() {
        let mut v = vec![3, 1, 4];
        assert_eq!(counting_sort_by_key(&mut v, 3, |&x| x), None);
        assert_eq!(v, [3, 1, 4]);
    }

    #[test]
    fn clustered_large_values_use_small_range() {
        let mut v: Vec<u32> = vec![4_000_000_010, 4_000_000_002, 4_000_000_007, 4_000_000_002];
        counting_sort(&mut v);
        assert_eq!(
            v,
            [4_000_000_002, 4_000_000_002, 4_000_000_007, 4_000_000_010]
        );
    }
}
