//! Exponential search.

use std::cmp::Ordering;

/// Like [`exponential_search`], but `cmp(x)` gives the ordering of element `x`
/// relative to the target.
pub fn exponential_search_by<T, F>(data: &[T], mut cmp: F) -> Option<usize>
where
    F: FnMut(&T) -> Ordering,
{
    let n = data.len();
    if n == 0 {
        return None;
    }
    let mut bound = 1;
    while bound < n && cmp(&data[bound]) == Ordering::Less {
        bound *= 2;
    }
    let mut lo = bound / 2;
    let mut hi = bound.min(n - 1) + 1;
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
pub fn exponential_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    exponential_search_by(data, |x| x.cmp(target))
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
    #[test]
    fn by_comparator_searches_descending_data() {
        let desc = [100, 80, 60, 40, 20, 10];
        assert_eq!(exponential_search_by(&desc, |x| 60.cmp(x)), Some(2));
        assert_eq!(exponential_search_by(&desc, |x| 55.cmp(x)), None);
    }
}
