//! Coin change: minimum number of coins.
//!
//! Finds the fewest coins that add up to an amount, or reports that the amount
//! cannot be made. Greedy selection is not enough in general: with coins 1, 3
//! and 4, the amount 6 needs two coins (3+3) even though the greedy choice of
//! 4 leaves 2 to be made with two 1s.
//!
//! `best[a]` is the smallest coin count for amount `a`, built from the entry
//! for `a - c` for each coin `c`. Reconstruction stores the coin that produced
//! each best entry and walks back from the target amount.
//!
//! - Time: O(n * amount) for `n` coins
//! - Space: O(amount)

/// Returns the fewest coins from `coins` that sum to `amount`, or `None` if impossible.
///
/// Coins may be used any number of times. Zero-value coins are ignored.
///
/// # Examples
///
/// ```
/// use algoforge::dp::coin_change_min::coin_change_min;
///
/// // Greedy would need three coins here; 3 + 3 needs only two.
/// assert_eq!(coin_change_min(&[1, 3, 4], 6), Some(2));
/// assert_eq!(coin_change_min(&[2], 3), None);
/// ```
pub fn coin_change_min(coins: &[usize], amount: usize) -> Option<usize> {
    coin_change_min_coins(coins, amount).map(|picked| picked.len())
}

/// Like [`coin_change_min`], but returns the coins themselves in ascending order.
///
/// # Examples
///
/// ```
/// use algoforge::dp::coin_change_min::coin_change_min_coins;
///
/// assert_eq!(coin_change_min_coins(&[1, 5, 10, 25], 63), Some(vec![1, 1, 1, 10, 25, 25]));
/// ```
pub fn coin_change_min_coins(coins: &[usize], amount: usize) -> Option<Vec<usize>> {
    // best[a] = fewest coins that sum to a, or None if a cannot be made.
    let mut best: Vec<Option<usize>> = vec![None; amount + 1];
    // last[a] = the coin whose addition reached the best count for a.
    let mut last = vec![0usize; amount + 1];
    best[0] = Some(0);
    for a in 1..=amount {
        for &coin in coins {
            if coin == 0 || coin > a {
                continue;
            }
            if let Some(prev) = best[a - coin] {
                let candidate = prev + 1;
                let improves = match best[a] {
                    Some(current) => candidate < current,
                    None => true,
                };
                if improves {
                    best[a] = Some(candidate);
                    last[a] = coin;
                }
            }
        }
    }

    best[amount]?;
    let mut picked = Vec::new();
    let mut a = amount;
    while a > 0 {
        picked.push(last[a]);
        a -= last[a];
    }
    picked.sort_unstable();
    Some(picked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_amount_needs_no_coins() {
        assert_eq!(coin_change_min(&[1, 2], 0), Some(0));
        assert_eq!(coin_change_min(&[], 0), Some(0));
    }

    #[test]
    fn impossible_amount_is_none() {
        assert_eq!(coin_change_min(&[2], 3), None);
        assert_eq!(coin_change_min(&[], 5), None);
        assert_eq!(coin_change_min_coins(&[2], 3), None);
    }

    #[test]
    fn mixes_denominations() {
        // 5 + 5 + 1
        assert_eq!(coin_change_min(&[1, 2, 5], 11), Some(3));
    }

    #[test]
    fn beats_greedy_choice() {
        // Greedy would take 4+1+1 (three coins); 3+3 needs only two.
        assert_eq!(coin_change_min(&[1, 3, 4], 6), Some(2));
    }

    #[test]
    fn coin_list_matches_count() {
        assert_eq!(
            coin_change_min_coins(&[1, 5, 10, 25], 63),
            Some(vec![1, 1, 1, 10, 25, 25])
        );
    }
}
