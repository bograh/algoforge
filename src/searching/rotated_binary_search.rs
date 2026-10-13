//! Rotated binary search.
//!
//! A sorted slice rotated at an unknown point, such as `[4, 5, 6, 0, 1, 2]`, is
//! still split into two sorted halves by any midpoint. Compare the target with the
//! bounds of the sorted half to decide which half can contain it, then discard the
//! other.
//!
//! With duplicate values, `data[lo] == data[mid]` cannot tell which half is sorted,
//! so the left end is dropped. This is what makes the worst case linear.
//!
//! - Time: O(log n) for distinct values, O(n) worst case with duplicates
//! - Space: O(1)
/// Searches a rotated sorted slice for `target`. Duplicate values are allowed; in
/// the worst case, when duplicates hide which half is sorted, this shrinks the
/// range one element at a time.
///
/// # Examples
///
/// ```
/// use algoforge::searching::rotated_binary_search::search_rotated;
///
/// let v = [4, 5, 6, 0, 1, 2];
/// assert_eq!(search_rotated(&v, &0), Some(3));
/// assert_eq!(search_rotated(&v, &3), None);
/// ```
pub fn search_rotated<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if data[mid] == *target {
            return Some(mid);
        }
        if data[lo] == data[mid] {
            // Equal ends hide the sorted half. The element at lo is not the
            // target (it equals data[mid]), so it can be dropped safely.
            lo += 1;
        } else if data[lo] < data[mid] {
            // The left half [lo, mid] is strictly increasing.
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
    #[test]
    fn duplicates_that_hide_the_sorted_half() {
        let v = [1, 1, 1, 1, 3, 1, 1];
        assert_eq!(search_rotated(&v, &3), Some(4));
        assert_eq!(search_rotated(&v, &2), None);
    }

    #[test]
    fn every_rotation_of_a_list_with_duplicates() {
        let sorted = [0, 0, 1, 1, 1, 2, 3, 3, 5, 5];
        for r in 0..sorted.len() {
            let rotated = rotate(&sorted, r);
            for x in &sorted {
                let i = search_rotated(&rotated, x).expect("present");
                assert_eq!(rotated[i], *x, "rotation {r}");
            }
            assert_eq!(search_rotated(&rotated, &4), None);
        }
    }
}
