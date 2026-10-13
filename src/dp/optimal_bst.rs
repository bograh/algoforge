//! Optimal binary search tree.

/// Returns the minimum expected search cost of a binary search tree over sorted keys.
///
/// `freq[i]` is the access frequency of the `i`-th key in sorted order. A key at depth
/// `d` (the root has depth 1) costs `d * freq`.
pub fn min_search_cost(freq: &[u64]) -> u64 {
    let n = freq.len();
    // prefix[i] is the sum of freq[..i], so a range sum is a subtraction.
    let mut prefix = vec![0u64; n + 1];
    for (i, f) in freq.iter().enumerate() {
        prefix[i + 1] = prefix[i] + f;
    }
    // cost[i][j] is the best cost for the keys in the half-open range i..j.
    let mut cost = vec![vec![0u64; n + 1]; n + 1];
    for len in 1..=n {
        for i in 0..=n - len {
            let j = i + len;
            // Try every key r in i..j as the root of this range.
            let best = (i..j)
                .map(|r| cost[i][r] + cost[r + 1][j])
                .min()
                .unwrap_or(0);
            // Every key in the range sits one level deeper under the root.
            cost[i][j] = best + prefix[j] - prefix[i];
        }
    }
    cost[0][n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_single_key() {
        assert_eq!(min_search_cost(&[]), 0);
        assert_eq!(min_search_cost(&[9]), 9);
    }

    #[test]
    fn two_keys_put_the_hot_key_at_the_root() {
        assert_eq!(min_search_cost(&[1, 10]), 12);
        assert_eq!(min_search_cost(&[10, 1]), 12);
    }

    #[test]
    fn three_keys_known_answer() {
        assert_eq!(min_search_cost(&[34, 8, 50]), 142);
    }

    #[test]
    fn uniform_frequencies_give_a_balanced_tree() {
        // Seven equal keys form a perfect tree: 1 key at depth 1, 2 at depth 2, 4 at depth 3.
        assert_eq!(min_search_cost(&[1; 7]), 1 + 2 * 2 + 4 * 3);
    }

    #[test]
    fn zero_frequencies_cost_nothing() {
        assert_eq!(min_search_cost(&[0, 0, 0, 0]), 0);
    }
}
