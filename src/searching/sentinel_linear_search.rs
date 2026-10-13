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
