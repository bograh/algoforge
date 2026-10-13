//! Jump search.

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn jump_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let n = data.len();
    if n == 0 {
        return None;
    }
    // Block size is ceil(sqrt(n)).
    let mut step = 1;
    while step * step < n {
        step += 1;
    }
    // Jump over whole blocks while their last element is still below the target.
    let mut start = 0;
    while start < n && data[(start + step).min(n) - 1] < *target {
        start += step;
    }
    let end = (start + step).min(n);
    (start..end).find(|&i| data[i] == *target)
}
