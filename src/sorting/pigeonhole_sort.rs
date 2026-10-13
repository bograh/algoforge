//! Pigeonhole sort.
//!
//! Counts how many times each possible key occurs, then writes the values back
//! in key order. Each key is a "pigeonhole", so the work depends on the number
//! of elements plus the width of the key range rather than on comparisons.
//! Values are integers, so equal values are indistinguishable and the sort is
//! effectively stable.
//!
//! - Time: O(n + k), where k = max - min + 1 is the key span
//! - Space: O(k) for the holes
//!
//! Inputs whose span is much wider than the input are rejected with
//! [`SpanTooLarge`] instead of allocating a huge table.

/// Error returned when the key range is too wide for pigeonhole sort to pay off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpanTooLarge {
    /// Number of distinct keys between the smallest and largest value.
    pub span: u128,
    /// Largest span accepted for the given input length.
    pub limit: u128,
}

impl std::fmt::Display for SpanTooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "key span {} exceeds the limit {}", self.span, self.limit)
    }
}

impl std::error::Error for SpanTooLarge {}

/// Sorts a slice of integers in ascending order using pigeonhole sort.
///
/// Returns [`SpanTooLarge`] and leaves `data` untouched when the spread between
/// the smallest and largest value exceeds `4 * data.len() + 16`.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::pigeonhole_sort::pigeonhole_sort;
///
/// let mut v: Vec<u8> = vec![3, 0, 2, 0];
/// pigeonhole_sort(&mut v).unwrap();
/// assert_eq!(v, [0, 0, 2, 3]);
/// ```
///
/// Wide ranges are refused:
///
/// ```
/// use algoforge::sorting::pigeonhole_sort::pigeonhole_sort;
///
/// let mut wide = vec![0i64, i64::MAX];
/// assert!(pigeonhole_sort(&mut wide).is_err());
/// ```
pub fn pigeonhole_sort<T: Copy + Into<i64>>(data: &mut [T]) -> Result<(), SpanTooLarge> {
    let keys: Vec<i64> = data.iter().map(|&x| x.into()).collect();
    let (Some(&min), Some(&max)) = (keys.iter().min(), keys.iter().max()) else {
        return Ok(());
    };
    let span = (i128::from(max) - i128::from(min)) as u128 + 1;
    let limit = 4 * data.len() as u128 + 16;
    if span > limit {
        return Err(SpanTooLarge { span, limit });
    }

    // One hole per possible key. Each hole counts its values and keeps one copy.
    let mut counts = vec![0usize; span as usize];
    let mut value: Vec<Option<T>> = vec![None; span as usize];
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed >> 33
    }

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<u8> = vec![];
        pigeonhole_sort(&mut empty).unwrap();
        assert!(empty.is_empty());
        let mut one = vec![5i32];
        pigeonhole_sort(&mut one).unwrap();
        assert_eq!(one, [5]);
    }

    #[test]
    fn sorts_negative_and_duplicate_values() {
        let mut v = vec![3, -2, 0, -2, 7, 3];
        pigeonhole_sort(&mut v).unwrap();
        assert_eq!(v, [-2, -2, 0, 3, 3, 7]);
    }

    #[test]
    fn sorts_all_byte_values_reversed() {
        let mut v: Vec<u8> = (0..=255).rev().collect();
        pigeonhole_sort(&mut v).unwrap();
        assert_eq!(v, (0..=255).collect::<Vec<u8>>());
    }

    #[test]
    fn sorts_small_range_with_many_duplicates() {
        let mut v: Vec<i16> = (0..200).map(|i| (i * 7 % 5) as i16 - 2).collect();
        let mut expected = v.clone();
        expected.sort();
        pigeonhole_sort(&mut v).unwrap();
        assert_eq!(v, expected);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut seed = 99;
        let mut v: Vec<i32> = (0..300)
            .map(|_| (lcg(&mut seed) % 500) as i32 - 250)
            .collect();
        let mut expected = v.clone();
        expected.sort();
        pigeonhole_sort(&mut v).unwrap();
        assert_eq!(v, expected);
    }

    #[test]
    fn rejects_wide_spans_without_touching_data() {
        let mut v = vec![i64::MIN, 0, i64::MAX];
        let before = v.clone();
        let err = pigeonhole_sort(&mut v).unwrap_err();
        assert_eq!(v, before);
        assert!(err.span > err.limit);
    }

    #[test]
    fn accepts_span_at_limit() {
        // For len 2 the limit is 24, so a span of exactly 24 values is accepted.
        let mut v = vec![0i32, 23];
        assert!(pigeonhole_sort(&mut v).is_ok());
        assert_eq!(v, [0, 23]);
    }
}
