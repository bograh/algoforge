//! Derangements.
//!
//! A derangement is a permutation with no fixed point, so no element stays in its
//! own position. The counts satisfy D(n) = (n - 1) * (D(n - 1) + D(n - 2)), which
//! gives roughly n!/e. Listing uses a backtracking search that skips the value
//! equal to each position, so no branch is spent on a fixed point.
//!
//! - Count time: O(n), space: O(1)
//! - Listing time: O(n * D(n)) for the output, space: O(n) for the search state

/// Counts the derangements of `n`: permutations of `0..n` with no fixed point.
/// Returns `None` if the count does not fit in a `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::derangements::count;
///
/// assert_eq!(count(4), Some(9));
/// ```
pub fn count(n: usize) -> Option<u64> {
    count_u128(n).and_then(|value| u64::try_from(value).ok())
}

/// Counts the derangements of `n` in a `u128`, which holds values up to `n = 33`.
/// Returns `None` on overflow.
pub fn count_u128(n: usize) -> Option<u128> {
    // D(n) = (n - 1) * (D(n - 1) + D(n - 2)), with D(0) = 1 and D(1) = 0.
    if n == 0 {
        return Some(1);
    }
    let mut below = 1u128; // D(k - 2)
    let mut current = 0u128; // D(k - 1)
    for k in 2..=n {
        let next = (k as u128 - 1).checked_mul(current.checked_add(below)?)?;
        below = current;
        current = next;
    }
    Some(current)
}

/// Lists every derangement of `0..n`, where entry `i` is the image of `i`.
///
/// # Examples
///
/// ```
/// use algoforge::math::derangements::derangements;
///
/// assert_eq!(derangements(3), vec![vec![1, 2, 0], vec![2, 0, 1]]);
/// ```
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_known_values() {
        assert_eq!(count(0), Some(1));
        assert_eq!(count(1), Some(0));
        assert_eq!(count(4), Some(9));
        assert_eq!(count(5), Some(44));
        assert_eq!(count(6), Some(265));
        assert_eq!(count(10), Some(1_334_961));
    }

    #[test]
    fn lists_derangements_of_three() {
        assert_eq!(derangements(3), vec![vec![1, 2, 0], vec![2, 0, 1]]);
    }

    #[test]
    fn enumeration_matches_count() {
        for n in 0..=7 {
            assert_eq!(derangements(n).len() as u64, count(n).unwrap());
        }
    }

    #[test]
    fn no_element_stays_fixed_and_result_is_a_permutation() {
        for d in derangements(6) {
            let mut sorted = d.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, (0..6).collect::<Vec<_>>());
            assert!(d.iter().enumerate().all(|(i, &v)| i != v));
        }
    }

    #[test]
    fn reports_overflow() {
        assert_eq!(count(20), Some(895_014_631_192_902_121));
        assert_eq!(count(25), None);
    }

    #[test]
    fn wide_count_holds_values_beyond_u64() {
        assert_eq!(count_u128(25).map(|v| v > u128::from(u64::MAX)), Some(true));
        assert_eq!(count_u128(20), Some(895_014_631_192_902_121));
    }
}
