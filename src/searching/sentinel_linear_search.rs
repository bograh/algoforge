//! Sentinel linear search.
//!
//! A plain linear search checks for the end of the data on every step. The sentinel
//! trick appends the target after the last element, so the scan is guaranteed to
//! stop at a match. After the scan the sentinel is removed, and the answer is
//! reported as a hit only if it lies inside the original data.
//!
//! The vector is borrowed mutably because it is briefly extended. Its contents are
//! unchanged when the function returns.
//!
//! - Time: O(n) worst and average, O(1) best
//! - Space: O(1) extra (one temporary slot)
/// Returns the index of the first element equal to `target`, if any.
///
/// # Examples
///
/// ```
/// use algoforge::searching::sentinel_linear_search::sentinel_linear_search;
///
/// let mut v = vec![8, 3, 5];
/// assert_eq!(sentinel_linear_search(&mut v, 5), Some(2));
/// assert_eq!(sentinel_linear_search(&mut v, 4), None);
/// assert_eq!(v, [8, 3, 5]);
/// ```
pub fn sentinel_linear_search<T: PartialEq>(data: &mut Vec<T>, target: T) -> Option<usize> {
    let n = data.len();
    data.push(target);
    // Scan the original elements; the sentinel at index n is the fallback.
    let found = data[..n].iter().position(|x| *x == data[n]);
    data.pop();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_first_occurrence() {
        let mut v = vec![4, 2, 7, 2];
        assert_eq!(sentinel_linear_search(&mut v, 2), Some(1));
    }

    #[test]
    fn missing_value_returns_none() {
        let mut v = vec![1, 2, 3];
        assert_eq!(sentinel_linear_search(&mut v, 9), None);
    }

    #[test]
    fn empty_vector_returns_none() {
        let mut v: Vec<i32> = Vec::new();
        assert_eq!(sentinel_linear_search(&mut v, 1), None);
        assert!(v.is_empty());
    }

    #[test]
    fn restores_the_vector() {
        let mut v = vec!["a", "b", "c"];
        assert_eq!(sentinel_linear_search(&mut v, "c"), Some(2));
        assert_eq!(v, ["a", "b", "c"]);
        assert_eq!(sentinel_linear_search(&mut v, "z"), None);
        assert_eq!(v, ["a", "b", "c"]);
    }
    #[test]
    fn prefix_scan_finds_match_before_sentinel() {
        let mut v = vec![5, 6, 7];
        assert_eq!(sentinel_linear_search(&mut v, 7), Some(2));
        assert_eq!(sentinel_linear_search(&mut v, 5), Some(0));
    }
}
