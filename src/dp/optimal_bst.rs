//! Optimal binary search tree.
//!
//! Given the access frequency of each key in sorted order, find the binary search
//! tree whose expected search cost is smallest. For a key sitting at depth `d`
//! (root = 1), each access costs `d` comparisons, so the tree minimises the sum of
//! `depth * frequency`.
//!
//! The recurrence tries every key as the root of each range of keys. The optimal
//! root of a range is monotone in the range endpoints (Knuth's bound), so the scan
//! only covers the roots of the two neighbouring ranges.
//!
//! - Time: O(n^2) with Knuth's bound (O(n^3) without it)
//! - Space: O(n^2) for the cost and root tables
/// Returns the minimum expected search cost of a binary search tree over sorted keys.
///
/// `freq[i]` is the access frequency of the `i`-th key in sorted order. A key at depth
/// `d` (the root has depth 1) costs `d * freq`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::optimal_bst::min_search_cost;
///
/// // Putting the frequent key 50 at the root gives the cheapest tree.
/// assert_eq!(min_search_cost(&[34, 8, 50]), 142);
/// assert_eq!(min_search_cost(&[1, 1, 1]), 1 + 2 * 2);
/// ```
pub fn min_search_cost(freq: &[u64]) -> u64 {
    let n = freq.len();
    let mut prefix = vec![0u64; n + 1];
    for (i, f) in freq.iter().enumerate() {
        prefix[i + 1] = prefix[i] + f;
    }
    let mut cost = vec![vec![0u64; n + 1]; n + 1];
    // root[i][j] is the root chosen for the range i..j.
    let mut root = vec![vec![0usize; n + 1]; n + 1];
    for i in 0..n {
        cost[i][i + 1] = freq[i];
        root[i][i + 1] = i;
    }
    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len;
            // Knuth's bound: the optimal root of i..j lies between the roots of
            // i..j-1 and i+1..j, which cuts the scan from O(n) to amortised O(1).
            let (lo, hi) = (root[i][j - 1], root[i + 1][j]);
            let (best_cost, best_root) = (lo..=hi)
                .map(|r| (cost[i][r] + cost[r + 1][j], r))
                .min()
                .unwrap_or((0, lo));
            cost[i][j] = best_cost + prefix[j] - prefix[i];
            root[i][j] = best_root;
        }
    }
    cost[0][n]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plain O(n^3) recurrence, used as a reference.
    fn cubic(freq: &[u64]) -> u64 {
        let n = freq.len();
        let mut cost = vec![vec![0u64; n + 1]; n + 1];
        for len in 1..=n {
            for i in 0..=n - len {
                let j = i + len;
                let sum: u64 = freq[i..j].iter().sum();
                let best = (i..j)
                    .map(|r| cost[i][r] + cost[r + 1][j])
                    .min()
                    .unwrap_or(0);
                cost[i][j] = best + sum;
            }
        }
        cost[0][n]
    }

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

    #[test]
    fn knuth_bound_matches_cubic_reference() {
        let mut state: u64 = 7;
        for len in 0..=12 {
            let freq: Vec<u64> = (0..len)
                .map(|_| {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    (state >> 33) % 100
                })
                .collect();
            assert_eq!(min_search_cost(&freq), cubic(&freq), "{freq:?}");
        }
    }
}
