//! Flash sort.
//!
//! A distribution sort that works on numbers rather than comparisons. Values are
//! mapped linearly onto about `0.43 n` classes between the minimum and maximum.
//! A prefix sum of the class sizes gives each class its region of the array, and
//! a cycle-leader permutation moves every element into its region in place. The
//! classes are then almost sorted, so a final insertion sort finishes the job.
//!
//! - Time: O(n) on uniformly distributed input, O(n^2) worst case
//! - Space: O(n) for the class table (`0.43 n` counters), O(1) auxiliary otherwise
//! - Stable: no
//!
//! Only finite values and infinities are meaningful here: NaN is rejected with
//! [`NotANumber`] because it has no place in the order.

/// Error returned when flash sort is given a NaN, which has no position in the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotANumber {
    /// Index of the first NaN in the input.
    pub index: usize,
}

impl std::fmt::Display for NotANumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "value at index {} is NaN", self.index)
    }
}

impl std::error::Error for NotANumber {}

/// Sorts a slice of floating-point numbers in ascending order using flash sort.
///
/// Returns [`NotANumber`] and leaves `data` untouched if any value is NaN.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::flash_sort::flash_sort;
///
/// let mut v = vec![0.7, -2.0, 0.1, 0.7];
/// flash_sort(&mut v).unwrap();
/// assert_eq!(v, [-2.0, 0.1, 0.7, 0.7]);
/// ```
///
/// NaN is refused:
///
/// ```
/// use algoforge::sorting::flash_sort::flash_sort;
///
/// let mut v = vec![1.0, f64::NAN];
/// assert!(flash_sort(&mut v).is_err());
/// ```
pub fn flash_sort(data: &mut [f64]) -> Result<(), NotANumber> {
    if let Some(index) = data.iter().position(|x| x.is_nan()) {
        return Err(NotANumber { index });
    }
    let n = data.len();
    if n < 2 {
        return Ok(());
    }
    let (min, max) = data
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &x| {
            (lo.min(x), hi.max(x))
        });
    if max <= min {
        return Ok(());
    }

    // About 0.43 n classes, as suggested by the original flash sort paper.
    let m = ((0.43 * n as f64) as usize).max(2);
    let scale = (m - 1) as f64 / (max - min);
    let class = |x: f64| (((x - min) * scale) as usize).min(m - 1);

    // ends[k]: exclusive end of class k, from a prefix sum of class sizes.
    let mut ends = vec![0usize; m];
    for &x in data.iter() {
        ends[class(x)] += 1;
    }
    for k in 1..m {
        ends[k] += ends[k - 1];
    }

    // next[k]: slots of class k at or above next[k] are filled, and they count down.
    let mut next = ends.clone();
    let mut j = 0;
    let mut placed = 0;
    while placed < n {
        let c = class(data[j]);
        if next[c] <= j && j < ends[c] {
            // Already in its final class region.
            j += 1;
            continue;
        }
        // Follow the cycle that starts at j, dropping each element into its class.
        let mut flash = data[j];
        loop {
            let c = class(flash);
            next[c] -= 1;
            placed += 1;
            let p = next[c];
            if p == j {
                data[j] = flash;
                break;
            }
            std::mem::swap(&mut data[p], &mut flash);
        }
    }

    // Classes are now in order; insertion sort fixes the order inside each class.
    for i in 1..n {
        let mut j = i;
        while j > 0 && data[j - 1] > data[j] {
            data.swap(j - 1, j);
            j -= 1;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-12;

    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed >> 33
    }

    fn assert_close(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < EPS, "{a} != {e}");
        }
    }

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<f64> = vec![];
        flash_sort(&mut empty).unwrap();
        assert!(empty.is_empty());
        let mut one = vec![2.5];
        flash_sort(&mut one).unwrap();
        assert_close(&one, &[2.5]);
    }

    #[test]
    fn sorts_mixed_signs_and_duplicates() {
        let mut v = vec![3.5, -1.25, 0.0, 3.5, -7.0, 2.0];
        flash_sort(&mut v).unwrap();
        assert_close(&v, &[-7.0, -1.25, 0.0, 2.0, 3.5, 3.5]);
    }

    #[test]
    fn all_equal_values_are_unchanged() {
        let mut v = vec![1.0; 10];
        flash_sort(&mut v).unwrap();
        assert_close(&v, &[1.0; 10]);
    }

    #[test]
    fn sorts_reversed_input() {
        let mut v: Vec<f64> = (0..100).rev().map(|i| i as f64 * 0.5).collect();
        flash_sort(&mut v).unwrap();
        let expected: Vec<f64> = (0..100).map(|i| i as f64 * 0.5).collect();
        assert_close(&v, &expected);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut seed = 2024;
        let mut v: Vec<f64> = (0..400)
            .map(|_| (lcg(&mut seed) % 2_000_000) as f64 / 1000.0 - 1000.0)
            .collect();
        let mut expected = v.clone();
        expected.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
        flash_sort(&mut v).unwrap();
        assert_close(&v, &expected);
    }

    #[test]
    fn rejects_nan_without_touching_data() {
        let mut v = vec![2.0, f64::NAN, 1.0];
        let err = flash_sort(&mut v).unwrap_err();
        assert_eq!(err, NotANumber { index: 1 });
        assert_eq!(v[0], 2.0);
        assert_eq!(v[2], 1.0);
    }
}
