//! Rotated binary search.

/// Searches a rotated sorted slice for `target`, assuming distinct values.
pub fn search_rotated<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if data[mid] == *target {
            return Some(mid);
        }
        if data[lo] <= data[mid] {
            // The left half [lo, mid] is sorted.
            if data[lo] <= *target && *target < data[mid] {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        } else {
            // The right half [mid, hi) is sorted.
            if data[mid] < *target && *target <= data[hi - 1] {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rotate(v: &[i32], r: usize) -> Vec<i32> {
        let mut out = v[r..].to_vec();
        out.extend_from_slice(&v[..r]);
        out
    }

    #[test]
    fn finds_every_value_at_every_rotation() {
        let sorted: Vec<i32> = (0..25).map(|i| i * 3).collect();
        for r in 0..sorted.len() {
            let rotated = rotate(&sorted, r);
            for x in &sorted {
                let i = search_rotated(&rotated, x).expect("present");
                assert_eq!(rotated[i], *x, "rotation {r}");
            }
        }
    }

    #[test]
    fn missing_values_return_none() {
        let rotated = [6, 7, 8, 0, 1, 2, 3];
        for t in [-1, 4, 5, 9] {
            assert_eq!(search_rotated(&rotated, &t), None);
        }
    }

    #[test]
    fn empty_and_single_element() {
        let empty: [i32; 0] = [];
        assert_eq!(search_rotated(&empty, &1), None);
        assert_eq!(search_rotated(&[5], &5), Some(0));
        assert_eq!(search_rotated(&[5], &4), None);
    }

    #[test]
    fn unrotated_input_still_works() {
        let v = [1, 2, 3, 4, 5];
        assert_eq!(search_rotated(&v, &4), Some(3));
    }
}
