//! Jump search.

use std::cmp::Ordering;

/// Like [`jump_search`], but `cmp(x)` gives the ordering of element `x`
/// relative to the target.
pub fn jump_search_by<T, F>(data: &[T], mut cmp: F) -> Option<usize>
where
    F: FnMut(&T) -> Ordering,
{
    let n = data.len();
    if n == 0 {
        return None;
    }
    let mut step = 1;
    while step * step < n {
        step += 1;
    }
    let mut start = 0;
    while start < n && cmp(&data[(start + step).min(n) - 1]) == Ordering::Less {
        start += step;
    }
    let end = (start + step).min(n);
    (start..end).find(|&i| cmp(&data[i]) == Ordering::Equal)
}

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn jump_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    jump_search_by(data, |x| x.cmp(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_position_for_many_lengths() {
        for n in 0..40usize {
            let v: Vec<usize> = (0..n).map(|i| i * 2).collect();
            for (i, x) in v.iter().enumerate() {
                assert_eq!(jump_search(&v, x), Some(i), "n = {n}");
            }
            for t in (1..2 * n).step_by(2) {
                assert_eq!(jump_search(&v, &t), None, "n = {n}, t = {t}");
            }
        }
    }

    #[test]
    fn empty_slice_returns_none() {
        let empty: [i32; 0] = [];
        assert_eq!(jump_search(&empty, &3), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [1, 4, 4, 4, 4, 4, 9];
        let i = jump_search(&v, &4).expect("4 is present");
        assert_eq!(v[i], 4);
    }

    #[test]
    fn strings_are_searchable() {
        let v = ["apple", "banana", "cherry", "date", "fig"];
        assert_eq!(jump_search(&v, &"date"), Some(3));
        assert_eq!(jump_search(&v, &"grape"), None);
    }
    #[test]
    fn by_comparator_searches_descending_data() {
        let desc = [90, 70, 50, 30, 10];
        assert_eq!(jump_search_by(&desc, |x| 50.cmp(x)), Some(2));
        assert_eq!(jump_search_by(&desc, |x| 60.cmp(x)), None);
    }
}
