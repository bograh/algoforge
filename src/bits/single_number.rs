//! Single number.

/// Returns the value that appears once when every other value appears twice.
pub fn single_number(data: &[u32]) -> Option<u32> {
    if data.is_empty() {
        return None;
    }
    // x ^ x == 0, so every pair cancels and the unpaired value survives.
    Some(data.iter().fold(0, |acc, &x| acc ^ x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_unpaired_value() {
        assert_eq!(single_number(&[4, 1, 2, 1, 2]), Some(4));
        assert_eq!(single_number(&[2, 2, 9]), Some(9));
    }

    #[test]
    fn single_element_is_its_own_answer() {
        assert_eq!(single_number(&[7]), Some(7));
    }

    #[test]
    fn empty_input_has_no_answer() {
        assert_eq!(single_number(&[]), None);
    }

    #[test]
    fn zero_can_be_the_answer() {
        assert_eq!(single_number(&[0, 5, 5, 3, 3]), Some(0));
        assert_eq!(single_number(&[0, 0, 9]), Some(9));
    }
}
