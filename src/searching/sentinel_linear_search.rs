//! Sentinel linear search.

/// Returns the index of the first element equal to `target`, if any.
pub fn sentinel_linear_search<T: PartialEq>(data: &mut Vec<T>, target: T) -> Option<usize> {
    let n = data.len();
    data.push(target);
    let mut i = 0;
    // The sentinel at index n always matches, so this loop cannot run past it.
    while data[i] != data[n] {
        i += 1;
    }
    data.pop();
    (i < n).then_some(i)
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
}
