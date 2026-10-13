//! Binary search.
//!
//! Repeatedly compares the target with the middle element of the remaining range
//! and discards the half that cannot contain it. The slice must already be sorted
//! in the order the comparison assumes.
//!
//! - Time: O(log n) worst, average and best
//! - Space: O(1)
use std::cmp::Ordering;

/// Binary searches a slice ordered by `cmp`. `cmp(x)` reports how the element
/// `x` compares with the target, so the slice must be sorted to match it.
///
/// # Examples
///
/// ```
/// use algoforge::searching::binary_search::binary_search_by;
///
/// let descending = [90, 70, 50, 30];
/// assert_eq!(binary_search_by(&descending, |x| 70.cmp(x)), Some(1));
/// ```
pub fn binary_search_by<T, F>(data: &[T], mut cmp: F) -> Option<usize>
where
    F: FnMut(&T) -> Ordering,
{
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match cmp(&data[mid]) {
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
            Ordering::Equal => return Some(mid),
        }
    }
    None
}

/// Returns the index of an element equal to `target` in a slice sorted ascending.
///
/// # Examples
///
/// ```
/// use algoforge::searching::binary_search::binary_search;
///
/// let primes = [2, 3, 5, 7, 11, 13];
/// assert_eq!(binary_search(&primes, &7), Some(3));
/// assert_eq!(binary_search(&primes, &4), None);
/// ```
pub fn binary_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    binary_search_by(data, |x| x.cmp(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_position() {
        let v = [1, 3, 5, 7, 9, 11];
        for (i, x) in v.iter().enumerate() {
            assert_eq!(binary_search(&v, x), Some(i));
        }
    }

    #[test]
    fn missing_values_return_none() {
        let v = [1, 3, 5, 7];
        for t in [0, 2, 4, 8] {
            assert_eq!(binary_search(&v, &t), None);
        }
    }

    #[test]
    fn empty_slice_returns_none() {
        let empty: [i32; 0] = [];
        assert_eq!(binary_search(&empty, &1), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [1, 2, 2, 2, 3];
        let i = binary_search(&v, &2).expect("2 is present");
        assert_eq!(v[i], 2);
    }

    #[test]
    fn agrees_with_contains_on_pseudo_random_data() {
        let mut seed: u64 = 11;
        let mut v: Vec<u32> = (0..200)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                ((seed >> 33) % 300) as u32
            })
            .collect();
        v.sort_unstable();
        for t in 0..300u32 {
            match binary_search(&v, &t) {
                Some(i) => assert_eq!(v[i], t),
                None => assert!(!v.contains(&t)),
            }
        }
    }
    #[test]
    fn by_comparator_handles_descending_order() {
        let desc = [9, 7, 5, 3];
        assert_eq!(binary_search_by(&desc, |x| 5.cmp(x)), Some(2));
        assert_eq!(binary_search_by(&desc, |x| 4.cmp(x)), None);
    }
}
