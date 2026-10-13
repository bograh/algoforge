//! Ternary search.

use std::cmp::Ordering;

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn ternary_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let mut lo = 0;
    let mut hi = data.len();
    while hi - lo >= 3 {
        let third = (hi - lo) / 3;
        let m1 = lo + third;
        let m2 = hi - third;
        match data[m1].cmp(target) {
            Ordering::Greater => hi = m1,
            Ordering::Equal => return Some(m1),
            Ordering::Less => match data[m2].cmp(target) {
                Ordering::Less => lo = m2 + 1,
                Ordering::Equal => return Some(m2),
                Ordering::Greater => {
                    lo = m1 + 1;
                    hi = m2;
                }
            },
        }
    }
    (lo..hi).find(|&i| data[i] == *target)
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
}
