//! Single number.
//!
//! When every value occurs twice except one, XOR of all elements is the answer,
//! because `x ^ x = 0` and `x ^ 0 = x`. The operation uses constant extra memory
//! and needs only one pass.
//!
//! Generalising to "every other value appears k times" needs per-bit counts. For
//! `k = 3`, the count of each bit modulo 3 is exactly the bit of the unpaired value.
//!
//! - Time: O(n) (and O(32 n) for the triple variant)
//! - Space: O(1)
/// Returns the value that appears once when every other value appears twice.
///
/// # Examples
///
/// ```
/// use algoforge::bits::single_number::single_number;
///
/// assert_eq!(single_number(&[4, 1, 2, 1, 2]), Some(4));
/// assert_eq!(single_number(&[]), None);
/// ```
pub fn single_number(data: &[u32]) -> Option<u32> {
    if data.is_empty() {
        return None;
    }
    // x ^ x == 0, so every pair cancels and the unpaired value survives.
    Some(data.iter().fold(0, |acc, &x| acc ^ x))
}

/// Returns the value that appears once when every other value appears three times.
///
/// # Examples
///
/// ```
/// use algoforge::bits::single_number::single_number_triple;
///
/// assert_eq!(single_number_triple(&[6, 6, 6, 11]), Some(11));
/// ```
pub fn single_number_triple(data: &[u32]) -> Option<u32> {
    if data.is_empty() {
        return None;
    }
    // For each bit position, the unpaired value contributes its bit once and every
    // other value contributes a multiple of three.
    let mut result = 0u32;
    for bit in 0..32 {
        let ones: usize = data.iter().map(|&x| ((x >> bit) & 1) as usize).sum();
        result |= ((ones % 3) as u32) << bit;
    }
    Some(result)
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
    #[test]
    fn triple_variant_finds_the_single_value() {
        assert_eq!(single_number_triple(&[2, 2, 2, 5]), Some(5));
        assert_eq!(single_number_triple(&[3, 3, 3, 8, 8, 8, 1]), Some(1));
        assert_eq!(
            single_number_triple(&[0, 0, 0, 4_000_000_000]),
            Some(4_000_000_000)
        );
        assert_eq!(single_number_triple(&[]), None);
    }
}
