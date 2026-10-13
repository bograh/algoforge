//! Linear search.

/// Returns the index of the first element equal to `target`, if any.
pub fn linear_search<T: PartialEq>(data: &[T], target: &T) -> Option<usize> {
    data.iter().position(|x| x == target)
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
}
