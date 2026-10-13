//! Integer partitions.

/// Counts the partitions of `n`: the ways to write it as a sum of positive integers,
/// ignoring order. Returns `None` if the count does not fit in a `u64`.
pub fn count(n: usize) -> Option<u64> {
    // ways[s] counts partitions of s using only the part sizes seen so far.
    let mut ways = vec![0u64; n + 1];
    ways[0] = 1;
    for part in 1..=n {
        for sum in part..=n {
            ways[sum] = ways[sum].checked_add(ways[sum - part])?;
        }
    }
    Some(ways[n])
}

/// Lists every partition of `n` as a non-increasing vector of parts.
pub fn partitions(n: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut current = Vec::new();
    extend(n, n, &mut current, &mut out);
    out
}

/// Appends parts to `current` that sum to `remaining`, each at most `max_part`.
fn extend(remaining: usize, max_part: usize, current: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
    if remaining == 0 {
        out.push(current.clone());
        return;
    }
    for part in (1..=remaining.min(max_part)).rev() {
        current.push(part);
        extend(remaining - part, part, current, out);
        current.pop();
    }
}
