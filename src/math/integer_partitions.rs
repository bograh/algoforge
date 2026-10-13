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
    fn reports_overflow() {
        assert_eq!(count(100), Some(190_569_292));
        assert_eq!(count(1000), None);
    }
}
