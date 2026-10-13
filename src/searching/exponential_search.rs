//! Exponential search.

use std::cmp::Ordering;

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn exponential_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let n = data.len();
    if n == 0 {
        return None;
    }
    // Double the probe until it reaches an element that is not less than target.
    let mut bound = 1;
    while bound < n && data[bound] < *target {
        bound *= 2;
    }
    // Index bound / 2 was already below target, so any match is in this window.
    let mut lo = bound / 2;
    let mut hi = bound.min(n - 1) + 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match data[mid].cmp(target) {
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
            Ordering::Equal => return Some(mid),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_position() {
        let v: Vec<u32> = (0..50).map(|i| i * 3).collect();
        for (i, x) in v.iter().enumerate() {
            assert_eq!(exponential_search(&v, x), Some(i));
        }
    }

    #[test]
    fn missing_values_return_none() {
        let v = [2, 4, 6, 8, 10];
        for t in [0, 1, 5, 11] {
            assert_eq!(exponential_search(&v, &t), None);
        }
    }

    #[test]
    fn empty_and_single_element() {
        let empty: [i32; 0] = [];
        assert_eq!(exponential_search(&empty, &1), None);
        assert_eq!(exponential_search(&[7], &7), Some(0));
        assert_eq!(exponential_search(&[7], &8), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [1, 5, 5, 5, 5, 9];
        let i = exponential_search(&v, &5).expect("5 is present");
        assert_eq!(v[i], 5);
    }
}
