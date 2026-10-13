//! Counting sort.

/// Sorts a slice of `u32` values by counting occurrences of each value.
pub fn counting_sort(data: &mut [u32]) {
    let Some(&max) = data.iter().max() else {
        return;
    };
    let mut counts = vec![0usize; max as usize + 1];
    for &x in data.iter() {
        counts[x as usize] += 1;
    }
    let mut i = 0;
    for (value, &count) in counts.iter().enumerate() {
        for _ in 0..count {
            data[i] = value as u32;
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
