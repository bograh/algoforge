//! Pigeonhole sort.

/// Sorts a slice of integers in ascending order using pigeonhole sort.
pub fn pigeonhole_sort<T: Copy + Into<i64>>(data: &mut [T]) {
    let keys: Vec<i64> = data.iter().map(|&x| x.into()).collect();
    let (Some(&min), Some(&max)) = (keys.iter().min(), keys.iter().max()) else {
        return;
    };
    let span = (i128::from(max) - i128::from(min)) as usize + 1;

    // One hole per possible key. Each hole counts its values and keeps one copy.
    let mut counts = vec![0usize; span];
    let mut value: Vec<Option<T>> = vec![None; span];
    for (&x, &key) in data.iter().zip(&keys) {
        let hole = (i128::from(key) - i128::from(min)) as usize;
        counts[hole] += 1;
        value[hole] = Some(x);
    }

    // Empty the holes in key order back into the slice.
    let mut next = 0;
    for (hole, &count) in counts.iter().enumerate() {
        if let Some(x) = value[hole] {
            data[next..next + count].fill(x);
            next += count;
        }
    }
}
