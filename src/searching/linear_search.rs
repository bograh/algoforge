//! Linear search.

/// Returns the index of the first element for which `pred` is true, if any.
pub fn linear_search_by<T, F>(data: &[T], pred: F) -> Option<usize>
where
    F: FnMut(&T) -> bool,
{
    data.iter().position(pred)
}

/// Returns the index of the first element equal to `target`, if any.
pub fn linear_search<T: PartialEq>(data: &[T], target: &T) -> Option<usize> {
    linear_search_by(data, |x| x == target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_first_occurrence() {
        assert_eq!(linear_search(&[4, 2, 7, 2], &2), Some(1));
    }

    #[test]
    fn missing_value_returns_none() {
        assert_eq!(linear_search(&[1, 2, 3], &9), None);
    }

    #[test]
    fn empty_slice_returns_none() {
        let empty: [i32; 0] = [];
        assert_eq!(linear_search(&empty, &1), None);
    }

    #[test]
    fn works_on_strings() {
        let words = ["ant", "bee", "cat"];
        assert_eq!(linear_search(&words, &"cat"), Some(2));
    }
    #[test]
    fn by_predicate_finds_first_match() {
        assert_eq!(linear_search_by(&[3, 8, 12, 5], |x| *x > 10), Some(2));
        assert_eq!(linear_search_by(&[3, 8], |x| *x > 10), None);
    }
}
