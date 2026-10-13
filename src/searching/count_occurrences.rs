//! Count occurrences.

/// Returns how many elements of the sorted slice `data` equal `target`.
pub fn count_occurrences<T: Ord>(data: &[T], target: &T) -> usize {
    let start = first_where(data, |x| x < target);
    let end = first_where(data, |x| x <= target);
    end - start
}

/// Returns the first index for which `before` is false. `before` must be true on a
/// prefix of the slice and false on the rest.
fn first_where<T, F>(data: &[T], before: F) -> usize
where
    F: Fn(&T) -> bool,
{
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if before(&data[mid]) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_duplicate_runs() {
        let v = [1, 2, 2, 2, 3, 5, 5];
        assert_eq!(count_occurrences(&v, &2), 3);
        assert_eq!(count_occurrences(&v, &5), 2);
        assert_eq!(count_occurrences(&v, &1), 1);
    }

    #[test]
    fn absent_values_count_zero() {
        let v = [1, 2, 4, 8];
        assert_eq!(count_occurrences(&v, &3), 0);
        assert_eq!(count_occurrences(&v, &0), 0);
        assert_eq!(count_occurrences(&v, &9), 0);
    }

    #[test]
    fn empty_slice_counts_zero() {
        let empty: [i32; 0] = [];
        assert_eq!(count_occurrences(&empty, &1), 0);
    }

    #[test]
    fn works_on_strings() {
        let words = ["apple", "fig", "fig", "fig", "plum"];
        assert_eq!(count_occurrences(&words, &"fig"), 3);
        assert_eq!(count_occurrences(&words, &"pear"), 0);
    }
}
