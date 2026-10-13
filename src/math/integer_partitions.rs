//! Integer partitions.
//!
//! A partition of `n` is a multiset of positive integers that sums to `n`. The
//! count `p(n)` is computed with a coin-change style table: each part size is
//! added in turn, and `ways[s]` accumulates the partitions of `s` that use only
//! the parts seen so far. Listing the partitions walks the same choices
//! depth-first, choosing parts in non-increasing order so each partition appears
//! exactly once.
//!
//! - Count time: O(n^2), space: O(n)
//! - Listing time: O(total output size) plus the pruned search
//! - Overflow: `count` returns `None` once a value no longer fits in a `u64`

/// Counts the partitions of `n`: the ways to write it as a sum of positive integers,
/// ignoring order. Returns `None` if the count does not fit in a `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::integer_partitions::count;
///
/// assert_eq!(count(5), Some(7));
/// ```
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
///
/// # Examples
///
/// ```
/// use algoforge::math::integer_partitions::partitions;
///
/// assert_eq!(partitions(3), vec![vec![3], vec![2, 1], vec![1, 1, 1]]);
/// ```
pub fn partitions(n: usize) -> Vec<Vec<usize>> {
    partitions_into_at_most(n, n)
}

/// Lists the partitions of `n` that use at most `max_parts` parts.
///
/// `partitions_into_at_most(0, k)` is `[[]]` for any `k`, and `partitions_into_at_most(n, 0)`
/// is empty for any `n > 0`.
pub fn partitions_into_at_most(n: usize, max_parts: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut current = Vec::new();
    extend(n, n, max_parts, &mut current, &mut out);
    out
}

/// Appends parts to `current` that sum to `remaining`, each at most `max_part`, using at
/// most `slots` more parts.
fn extend(
    remaining: usize,
    max_part: usize,
    slots: usize,
    current: &mut Vec<usize>,
    out: &mut Vec<Vec<usize>>,
) {
    if remaining == 0 {
        out.push(current.clone());
        return;
    }
    if slots == 0 {
        return;
    }
    for part in (1..=remaining.min(max_part)).rev() {
        current.push(part);
        extend(remaining - part, part, slots - 1, current, out);
        current.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_small_values() {
        assert_eq!(count(0), Some(1));
        assert_eq!(count(1), Some(1));
        assert_eq!(count(5), Some(7));
        assert_eq!(count(10), Some(42));
    }

    #[test]
    fn lists_partitions_of_four_in_order() {
        assert_eq!(
            partitions(4),
            vec![
                vec![4],
                vec![3, 1],
                vec![2, 2],
                vec![2, 1, 1],
                vec![1, 1, 1, 1]
            ]
        );
    }

    #[test]
    fn enumeration_matches_count() {
        for n in 0..=20 {
            assert_eq!(partitions(n).len() as u64, count(n).unwrap());
        }
    }

    #[test]
    fn every_partition_sums_to_n_and_is_sorted() {
        for p in partitions(15) {
            assert_eq!(p.iter().sum::<usize>(), 15);
            assert!(p.windows(2).all(|w| w[0] >= w[1]));
        }
    }

    #[test]
    fn limits_number_of_parts() {
        assert_eq!(
            partitions_into_at_most(6, 2),
            vec![vec![6], vec![5, 1], vec![4, 2], vec![3, 3]]
        );
        assert!(partitions_into_at_most(3, 0).is_empty());
        assert_eq!(partitions_into_at_most(0, 0), vec![Vec::<usize>::new()]);
    }

    #[test]
    fn reports_overflow() {
        assert_eq!(count(100), Some(190_569_292));
        assert_eq!(count(1000), None);
    }
}
