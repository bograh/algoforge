//! Ternary search.
//!
//! Each step probes two points that split the current range into thirds. Since the
//! slice is sorted, a probe that is too large rules out everything from it onwards,
//! and a probe that is too small rules out everything before it. Only one third
//! survives, so the range shrinks by a factor of about 2/3 per step.
//!
//! Binary search does fewer comparisons on sorted arrays. This variant is included
//! as a clear model of the ternary idea, and it is the same shape used for
//! searching unimodal functions.
//!
//! - Time: O(log n) with about 2 log3 n comparisons
//! - Space: O(1)
use std::cmp::Ordering;

/// Like [`ternary_search`], but `cmp(x)` gives the ordering of element `x`
/// relative to the target.
///
/// # Examples
///
/// ```
/// use algoforge::searching::ternary_search::ternary_search_by;
///
/// let desc = [9, 7, 5, 3, 1];
/// assert_eq!(ternary_search_by(&desc, |x| 3.cmp(x)), Some(3));
/// ```
pub fn ternary_search_by<T, F>(data: &[T], mut cmp: F) -> Option<usize>
where
    F: FnMut(&T) -> Ordering,
{
    let mut lo = 0;
    let mut hi = data.len();
    while hi - lo >= 3 {
        let third = (hi - lo) / 3;
        let m1 = lo + third;
        let m2 = hi - third;
        match cmp(&data[m1]) {
            Ordering::Greater => hi = m1,
            Ordering::Equal => return Some(m1),
            Ordering::Less => match cmp(&data[m2]) {
                Ordering::Less => lo = m2 + 1,
                Ordering::Equal => return Some(m2),
                Ordering::Greater => {
                    lo = m1 + 1;
                    hi = m2;
                }
            },
        }
    }
    (lo..hi).find(|&i| cmp(&data[i]) == Ordering::Equal)
}

/// Returns the index of an element equal to `target` in a slice sorted ascending.
///
/// # Examples
///
/// ```
/// use algoforge::searching::ternary_search::ternary_search;
///
/// let v = ["ant", "bee", "cat", "dog"];
/// assert_eq!(ternary_search(&v, &"dog"), Some(3));
/// assert_eq!(ternary_search(&v, &"emu"), None);
/// ```
pub fn ternary_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    ternary_search_by(data, |x| x.cmp(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_position_for_many_lengths() {
        for n in 0..40usize {
            let v: Vec<usize> = (0..n).map(|i| i * 2).collect();
            for (i, x) in v.iter().enumerate() {
                assert_eq!(ternary_search(&v, x), Some(i), "n = {n}");
            }
            for t in (1..2 * n).step_by(2) {
                assert_eq!(ternary_search(&v, &t), None, "n = {n}, t = {t}");
            }
        }
    }

    #[test]
    fn empty_slice_returns_none() {
        let empty: [i32; 0] = [];
        assert_eq!(ternary_search(&empty, &3), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [2, 2, 2, 2, 2, 2, 2];
        let i = ternary_search(&v, &2).expect("2 is present");
        assert_eq!(v[i], 2);
    }

    #[test]
    fn strings_are_searchable() {
        let v = ["ant", "bee", "cat", "dog"];
        assert_eq!(ternary_search(&v, &"cat"), Some(2));
        assert_eq!(ternary_search(&v, &"cow"), None);
    }
    #[test]
    fn by_comparator_searches_descending_data() {
        let desc = [90, 70, 50, 30, 10];
        assert_eq!(ternary_search_by(&desc, |x| 30.cmp(x)), Some(3));
        assert_eq!(ternary_search_by(&desc, |x| 40.cmp(x)), None);
    }
}
