//! Derangements.

/// Counts the derangements of `n`: permutations of `0..n` with no fixed point.
/// Returns `None` if the count does not fit in a `u64`.
pub fn count(n: usize) -> Option<u64> {
    // D(n) = (n - 1) * (D(n - 1) + D(n - 2)), with D(0) = 1 and D(1) = 0.
    if n == 0 {
        return Some(1);
    }
    let mut below = 1u64; // D(k - 2)
    let mut current = 0u64; // D(k - 1)
    for k in 2..=n {
        let next = (k as u64 - 1).checked_mul(current.checked_add(below)?)?;
        below = current;
        current = next;
    }
    Some(current)
}

/// Lists every derangement of `0..n`, where entry `i` is the image of `i`.
pub fn derangements(n: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut used = vec![false; n];
    let mut current = Vec::with_capacity(n);
    build(0, n, &mut used, &mut current, &mut out);
    out
}

/// Fills position `pos` onwards with unused values, skipping any value equal to its
/// position so that no element stays fixed.
fn build(
    pos: usize,
    n: usize,
    used: &mut [bool],
    current: &mut Vec<usize>,
    out: &mut Vec<Vec<usize>>,
) {
    if pos == n {
        out.push(current.clone());
        return;
    }
    for value in 0..n {
        if used[value] || value == pos {
            continue;
        }
        used[value] = true;
        current.push(value);
        build(pos + 1, n, used, current, out);
        current.pop();
        used[value] = false;
    }
}
