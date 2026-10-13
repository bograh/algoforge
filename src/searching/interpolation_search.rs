//! Interpolation search.

/// Returns the index of an element equal to `target` in a sorted slice of integers.
pub fn interpolation_search(data: &[i64], target: i64) -> Option<usize> {
    if data.is_empty() {
        return None;
    }
    let mut lo = 0;
    let mut hi = data.len() - 1;
    while lo <= hi && data[lo] <= target && target <= data[hi] {
        if data[lo] == data[hi] {
            return (data[lo] == target).then_some(lo);
        }
        // Guess the position from where the target falls between the two bounds.
        let offset = (target - data[lo]) * (hi - lo) as i64;
        let pos = lo + (offset / (data[hi] - data[lo])) as usize;
        if data[pos] == target {
            return Some(pos);
        }
        if data[pos] < target {
            lo = pos + 1;
        } else {
            if pos == 0 {
                return None;
            }
            hi = pos - 1;
        }
    }
    None
}
