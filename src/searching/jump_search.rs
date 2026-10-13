//! Jump search.

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn jump_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let n = data.len();
    if n == 0 {
        return None;
    }
    // Block size is ceil(sqrt(n)).
    let mut step = 1;
    while step * step < n {
        step += 1;
    }
    // Jump over whole blocks while their last element is still below the target.
    let mut start = 0;
    while start < n && data[(start + step).min(n) - 1] < *target {
        start += step;
    }
    let end = (start + step).min(n);
    (start..end).find(|&i| data[i] == *target)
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
}
