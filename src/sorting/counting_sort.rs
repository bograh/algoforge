//! Counting sort.

/// Sorts a slice of `u32` values by counting occurrences of each value.
///
/// Counts are indexed from the minimum value rather than from zero, so a slice
/// of large but tightly clustered values needs only `max - min + 1` buckets.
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
