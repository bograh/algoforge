//! Bucket sort.

use std::cmp::Ordering;

/// Sorts a slice of `f64` values in `[0, 1)` by distributing them into buckets.
///
/// Returns `None`, leaving `data` unchanged, if any value is outside `[0, 1)`.
pub fn bucket_sort(data: &mut [f64]) -> Option<()> {
    if data.iter().any(|&x| !(0.0..1.0).contains(&x)) {
        return None;
    }
    let n = data.len();
    let mut buckets: Vec<Vec<f64>> = vec![Vec::new(); n];
    for &x in data.iter() {
        let index = ((x * n as f64) as usize).min(n.saturating_sub(1));
        buckets[index].push(x);
    }
    let mut i = 0;
    for bucket in buckets.iter_mut() {
        insertion_sort(bucket);
        for &x in bucket.iter() {
            data[i] = x;
            i += 1;
        }
    }
    Some(())
}

/// Insertion sort for the small per-bucket vectors.
fn insertion_sort(values: &mut [f64]) {
    for i in 1..values.len() {
        let mut j = i;
        while j > 0 && values[j - 1].partial_cmp(&values[j]) == Some(Ordering::Greater) {
            values.swap(j - 1, j);
            j -= 1;
        }
    }
}
