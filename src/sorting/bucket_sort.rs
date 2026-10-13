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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<f64> = vec![];
        assert_eq!(bucket_sort(&mut empty), Some(()));
        assert!(empty.is_empty());
        let mut one = vec![0.5];
        assert_eq!(bucket_sort(&mut one), Some(()));
        assert_eq!(one, [0.5]);
    }

    #[test]
    fn sorts_values_with_duplicates() {
        let mut v = vec![0.42, 0.32, 0.23, 0.52, 0.25, 0.47, 0.51, 0.42];
        bucket_sort(&mut v).unwrap();
        assert_eq!(v, [0.23, 0.25, 0.32, 0.42, 0.42, 0.47, 0.51, 0.52]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<f64> = (0..20).rev().map(|i| i as f64 / 20.0).collect();
        bucket_sort(&mut v).unwrap();
        let expected: Vec<f64> = (0..20).map(|i| i as f64 / 20.0).collect();
        assert_eq!(v, expected);
    }

    #[test]
    fn rejects_values_outside_unit_interval() {
        let mut high = vec![0.1, 1.0];
        assert_eq!(bucket_sort(&mut high), None);
        assert_eq!(high, [0.1, 1.0]);

        let mut negative = vec![-0.1, 0.2];
        assert_eq!(bucket_sort(&mut negative), None);

        let mut nan = vec![0.3, f64::NAN];
        assert_eq!(bucket_sort(&mut nan), None);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x6A09_E667_F3BC_C908;
        let mut v: Vec<f64> = (0..200)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 11) as f64 / (1u64 << 53) as f64
            })
            .collect();
        let mut expected = v.clone();
        expected.sort_by(|a, b| a.partial_cmp(b).unwrap());
        bucket_sort(&mut v).unwrap();
        assert_eq!(v, expected);
    }
}
