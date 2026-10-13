//! Hamming distance between equal-length strings.
//!
//! The Hamming distance counts positions where two sequences of equal length
//! disagree. Strings are walked by Unicode scalar value, so multi-byte characters
//! count once. Length is only known by walking both iterators in lockstep, which
//! also lets the function stop early at the first length mismatch.
//!
//! - Time: O(n), where n is the length of the shorter string up to the mismatch
//! - Space: O(1) for `distance`; O(d) for `mismatch_positions` with d differences
//! - Undefined lengths are reported as `None` rather than as a distance

/// Returns the number of character positions at which `a` and `b` differ.
/// Lengths are compared in Unicode scalar values, and `None` is returned when
/// the strings have different lengths.
///
/// # Examples
///
/// ```
/// use algoforge::strings::hamming_str::distance;
///
/// assert_eq!(distance("karolin", "kathrin"), Some(3));
/// assert_eq!(distance("abc", "ab"), None);
/// ```
pub fn distance(a: &str, b: &str) -> Option<usize> {
    let mut left = a.chars();
    let mut right = b.chars();
    let mut differences = 0;
    loop {
        match (left.next(), right.next()) {
            (Some(x), Some(y)) => differences += usize::from(x != y),
            (None, None) => return Some(differences),
            _ => return None,
        }
    }
}

/// Returns the character indices at which `a` and `b` differ, in increasing
/// order, or `None` when the lengths differ. `distance` is the length of this list.
///
/// # Examples
///
/// ```
/// use algoforge::strings::hamming_str::mismatch_positions;
///
/// assert_eq!(mismatch_positions("1011101", "1001001"), Some(vec![2, 4]));
/// ```
pub fn mismatch_positions(a: &str, b: &str) -> Option<Vec<usize>> {
    let mut left = a.chars();
    let mut right = b.chars();
    let mut positions = Vec::new();
    let mut index = 0;
    loop {
        match (left.next(), right.next()) {
            (Some(x), Some(y)) => {
                if x != y {
                    positions.push(index);
                }
                index += 1;
            }
            (None, None) => return Some(positions),
            _ => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_examples() {
        assert_eq!(distance("karolin", "kathrin"), Some(3));
        assert_eq!(distance("1011101", "1001001"), Some(2));
        assert_eq!(distance("abc", "abd"), Some(1));
    }

    #[test]
    fn identical_and_empty_strings() {
        assert_eq!(distance("same", "same"), Some(0));
        assert_eq!(distance("", ""), Some(0));
    }

    #[test]
    fn unequal_lengths_are_rejected() {
        assert_eq!(distance("abc", "ab"), None);
        assert_eq!(distance("", "x"), None);
    }

    #[test]
    fn counts_characters_not_bytes() {
        // 'é' is two bytes in UTF-8 but one character.
        assert_eq!(distance("héllo", "hello"), Some(1));
        assert_eq!(distance("héllo", "hallo"), Some(1));
    }

    #[test]
    fn mismatch_positions_list_each_difference() {
        assert_eq!(
            mismatch_positions("karolin", "kathrin"),
            Some(vec![2, 3, 4])
        );
        assert_eq!(mismatch_positions("same", "same"), Some(vec![]));
        assert_eq!(mismatch_positions("ab", "abc"), None);
        assert_eq!(mismatch_positions("héllo", "hallo"), Some(vec![1]));
    }
}
