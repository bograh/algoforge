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
