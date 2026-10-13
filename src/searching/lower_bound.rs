//! Lower bound.

/// Returns the first index whose element is not less than `target`.
pub fn lower_bound<T: Ord>(data: &[T], target: &T) -> usize {
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if data[mid] < *target {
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
    fn insertion_point_before_duplicates() {
        let v = [1, 2, 2, 2, 5];
        assert_eq!(lower_bound(&v, &2), 1);
        assert_eq!(lower_bound(&v, &5), 4);
    }

    #[test]
    fn values_outside_the_range() {
        let v = [10, 20, 30];
        assert_eq!(lower_bound(&v, &5), 0);
        assert_eq!(lower_bound(&v, &35), 3);
    }

    #[test]
    fn missing_value_between_elements() {
        let v = [10, 20, 30];
        assert_eq!(lower_bound(&v, &25), 2);
    }

    #[test]
    fn empty_slice_gives_zero() {
        let empty: [i32; 0] = [];
        assert_eq!(lower_bound(&empty, &1), 0);
    }
}
