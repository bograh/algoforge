//! Fibonacci search.

use std::cmp::Ordering;

/// Like [`fibonacci_search`], but `cmp(x)` gives the ordering of element `x`
/// relative to the target.
pub fn fibonacci_search_by<T, F>(data: &[T], mut cmp: F) -> Option<usize>
where
    F: FnMut(&T) -> Ordering,
{
    let n = data.len() as isize;
    if n == 0 {
        return None;
    }
    let mut fib_m2: isize = 0;
    let mut fib_m1: isize = 1;
    let mut fib: isize = 1;
    while fib < n {
        fib_m2 = fib_m1;
        fib_m1 = fib;
        fib = fib_m1 + fib_m2;
    }

    let mut offset: isize = -1;
    while fib > 1 {
        let i = (offset + fib_m2).min(n - 1);
        match cmp(&data[i as usize]) {
            Ordering::Less => {
                fib = fib_m1;
                fib_m1 = fib_m2;
                fib_m2 = fib - fib_m1;
                offset = i;
            }
            Ordering::Greater => {
                fib = fib_m2;
                fib_m1 -= fib_m2;
                fib_m2 = fib - fib_m1;
            }
            Ordering::Equal => return Some(i as usize),
        }
    }
    let last = offset + 1;
    if fib_m1 == 1 && last < n && cmp(&data[last as usize]) == Ordering::Equal {
        return Some(last as usize);
    }
    None
}

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn fibonacci_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    fibonacci_search_by(data, |x| x.cmp(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_for_every_length_up_to_sixty() {
        for n in 0..60usize {
            let v: Vec<usize> = (0..n).map(|i| i * 2).collect();
            for (i, x) in v.iter().enumerate() {
                assert_eq!(fibonacci_search(&v, x), Some(i), "n = {n}");
            }
            for t in (1..2 * n).step_by(2) {
                assert_eq!(fibonacci_search(&v, &t), None, "n = {n}, t = {t}");
            }
        }
    }

    #[test]
    fn empty_slice_returns_none() {
        let empty: [i32; 0] = [];
        assert_eq!(fibonacci_search(&empty, &3), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [3, 3, 3, 3, 3, 3, 3, 3, 3, 3];
        let i = fibonacci_search(&v, &3).expect("3 is present");
        assert_eq!(v[i], 3);
    }

    #[test]
    fn strings_are_searchable() {
        let v = ["ant", "bee", "cat", "dog", "eel"];
        assert_eq!(fibonacci_search(&v, &"dog"), Some(3));
        assert_eq!(fibonacci_search(&v, &"cow"), None);
    }
    #[test]
    fn by_comparator_searches_descending_data() {
        let desc = [90, 70, 50, 30, 10, 5];
        assert_eq!(fibonacci_search_by(&desc, |x| 30.cmp(x)), Some(3));
        assert_eq!(fibonacci_search_by(&desc, |x| 40.cmp(x)), None);
    }
}
