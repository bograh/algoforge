//! Hamming distance between equal-length strings.

/// Returns the number of character positions at which `a` and `b` differ.
/// Lengths are compared in Unicode scalar values, and `None` is returned when
/// the strings have different lengths.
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
