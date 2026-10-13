//! Single number.

/// Returns the value that appears once when every other value appears twice.
pub fn single_number(data: &[u32]) -> Option<u32> {
    if data.is_empty() {
        return None;
    }
    // x ^ x == 0, so every pair cancels and the unpaired value survives.
    Some(data.iter().fold(0, |acc, &x| acc ^ x))
}
