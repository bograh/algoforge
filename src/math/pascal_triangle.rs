//! Pascal's triangle.

/// Returns row `n` of Pascal's triangle, where row 0 is `[1]`. Returns `None` on overflow.
pub fn row(n: usize) -> Option<Vec<u64>> {
    let mut current = vec![1u64];
    for _ in 0..n {
        let mut next = Vec::with_capacity(current.len() + 1);
        next.push(1);
        for pair in current.windows(2) {
            next.push(pair[0].checked_add(pair[1])?);
        }
        next.push(1);
        current = next;
    }
    Some(current)
}

/// Returns the first `rows` rows of Pascal's triangle. Returns `None` on overflow.
pub fn triangle(rows: usize) -> Option<Vec<Vec<u64>>> {
    (0..rows).map(row).collect()
}

/// Returns the binomial coefficient `C(n, k)`, or `None` if `k > n` or on overflow.
pub fn binomial(n: usize, k: usize) -> Option<u64> {
    row(n)?.get(k).copied()
}
