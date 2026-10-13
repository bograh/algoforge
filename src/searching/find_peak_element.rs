//! Find peak element.
//!
//! A peak is an element that is greater than its left neighbour and not less than
//! its right neighbour; the ends count as having an absent neighbour, which is
//! treated as smaller. Every non-empty slice has at least one peak.
//!
//! Look at the middle pair. If the slope rises (`data[mid] < data[mid + 1]`), a
//! peak must lie to the right, because the values cannot keep rising forever
//! without topping out inside the slice. Otherwise a peak lies at `mid` or to its
//! left. Each step halves the range.
//!
//! - Time: O(log n)
//! - Space: O(1)
/// Returns the index of a peak: an element greater than its left neighbour and not
/// less than its right neighbour. Returns `None` for empty input.
///
/// # Examples
///
/// ```
/// use algoforge::searching::find_peak_element::find_peak;
///
/// let v = [1, 3, 7, 4, 2];
/// assert_eq!(find_peak(&v), Some(2));
/// ```
pub fn find_peak<T: Ord>(data: &[T]) -> Option<usize> {
    if data.is_empty() {
        return None;
    }
    let mut lo = 0;
    let mut hi = data.len() - 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        // Rising slope: a peak exists strictly to the right of mid.
        // Otherwise a peak exists at mid or to its left.
        if data[mid] < data[mid + 1] {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Some(lo)
}

/// Returns every peak index in increasing order. A peak is an element greater than
/// its left neighbour (if any) and not less than its right neighbour (if any).
///
/// # Examples
///
/// ```
/// use algoforge::searching::find_peak_element::find_all_peaks;
///
/// assert_eq!(find_all_peaks(&[1, 3, 2, 5, 4]), vec![1, 3]);
/// ```
pub fn find_all_peaks<T: Ord>(data: &[T]) -> Vec<usize> {
    (0..data.len())
        .filter(|&i| {
            (i == 0 || data[i - 1] < data[i]) && (i + 1 == data.len() || data[i] >= data[i + 1])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_peak<T: Ord>(data: &[T], i: usize) -> bool {
        (i == 0 || data[i - 1] < data[i]) && (i + 1 == data.len() || data[i] >= data[i + 1])
    }

    #[test]
    fn single_element_is_a_peak() {
        assert_eq!(find_peak(&[42]), Some(0));
        let empty: [i32; 0] = [];
        assert_eq!(find_peak(&empty), None);
    }

    #[test]
    fn simple_mountain() {
        let v = [1, 2, 3, 1];
        assert_eq!(find_peak(&v), Some(2));
    }

    #[test]
    fn monotone_input_has_an_endpoint_peak() {
        assert_eq!(find_peak(&[1, 2, 3, 4, 5]), Some(4));
        assert_eq!(find_peak(&[5, 4, 3, 2, 1]), Some(0));
    }

    #[test]
    fn returned_index_is_always_a_peak() {
        let inputs: [&[i32]; 5] = [
            &[1, 2, 1, 3, 5, 6, 4],
            &[9, 1, 9, 1, 9],
            &[1, 2, 2, 1],
            &[3, 3, 3],
            &[0, 2, 4, 6, 5, 3, 1, 7, 8],
        ];
        for v in inputs {
            let i = find_peak(v).expect("non-empty");
            assert!(is_peak(v, i), "{v:?} -> {i}");
        }
    }
    #[test]
    fn all_peaks_lists_each_local_maximum() {
        assert_eq!(find_all_peaks(&[1, 3, 2, 5, 4, 0]), vec![1, 3]);
        assert_eq!(find_all_peaks(&[1, 2, 2, 1]), vec![1]);
        let empty: [i32; 0] = [];
        assert!(find_all_peaks(&empty).is_empty());
    }
}
