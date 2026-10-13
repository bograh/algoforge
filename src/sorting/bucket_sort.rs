//! Bucket sort.
//!
//! Distributes values into buckets according to their magnitude, sorts each bucket
//! on its own, and concatenates the buckets. The slice is split into `n` buckets
//! spanning the observed `[min, max]` range, so values spread roughly evenly give
//! buckets of about one element each.
//!
//! Each bucket is sorted with insertion sort, which keeps the sort stable. Since
//! values are gathered back in bucket order and buckets preserve input order, equal
//! values keep their relative positions.
//!
//! Only finite floating-point values are accepted, because NaN has no position in
//! the ordering and infinities cannot be scaled. For `f64`, the scaling is an
//! approximation, so the sort uses only comparisons inside each bucket.
//!
//! - Time: O(n + k) expected for uniform input, O(n^2) worst case when most values share one bucket
//! - Space: O(n) for the buckets
//! - Stable: yes

use std::cmp::Ordering;

/// Sorts a slice of finite `f64` values by distributing them into buckets.
///
/// Values are scaled from the observed `[min, max]` range onto the buckets, so
/// any finite inputs are accepted. Returns `None`, leaving `data` unchanged,
/// if any value is NaN or infinite.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bucket_sort::bucket_sort;
///
/// let mut v = vec![0.78, 0.17, 0.39, 0.26];
/// assert_eq!(bucket_sort(&mut v), Some(()));
/// assert_eq!(v, [0.17, 0.26, 0.39, 0.78]);
/// ```
pub fn bucket_sort(data: &mut [f64]) -> Option<()> {
    if data.iter().any(|x| !x.is_finite()) {
        return None;
    }
    let n = data.len();
    if n < 2 {
        return Some(());
    }
    let min = data.iter().copied().fold(f64::INFINITY, f64::min);
    let max = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = max - min;
    let mut buckets: Vec<Vec<f64>> = vec![Vec::new(); n];
    for &x in data.iter() {
        let scaled = if span > 0.0 { (x - min) / span } else { 0.0 };
        let index = ((scaled * n as f64) as usize).min(n - 1);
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
    fn rejects_non_finite_values() {
        let mut nan = vec![0.3, f64::NAN];
        assert_eq!(bucket_sort(&mut nan), None);
        assert!(nan[0] == 0.3);

        let mut inf = vec![0.1, f64::INFINITY];
        assert_eq!(bucket_sort(&mut inf), None);
    }

    #[test]
    fn sorts_negative_and_out_of_unit_values() {
        let mut v = vec![3.5, -2.0, 0.0, 10.25, -0.5];
        bucket_sort(&mut v).unwrap();
        assert_eq!(v, [-2.0, -0.5, 0.0, 3.5, 10.25]);
    }

    #[test]
    fn constant_input_is_unchanged() {
        let mut v = vec![4.0; 6];
        bucket_sort(&mut v).unwrap();
        assert_eq!(v, [4.0; 6]);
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
