//! Coin change: minimum number of coins.

/// Returns the fewest coins from `coins` that sum to `amount`, or `None` if impossible.
///
/// Coins may be used any number of times.
pub fn coin_change_min(coins: &[usize], amount: usize) -> Option<usize> {
    // best[a] = fewest coins that sum to a, or None if a cannot be made.
    let mut best: Vec<Option<usize>> = vec![None; amount + 1];
    best[0] = Some(0);
    for a in 1..=amount {
        for &coin in coins {
            if coin == 0 || coin > a {
                continue;
            }
            if let Some(prev) = best[a - coin] {
                let candidate = prev + 1;
                best[a] = Some(match best[a] {
                    Some(current) => current.min(candidate),
                    None => candidate,
                });
            }
        }
    }
    best[amount]
}

/// Like [`coin_change_min`], but returns the coins themselves in ascending order.
pub fn coin_change_min_coins(_coins: &[usize], _amount: usize) -> Option<Vec<usize>> {
    todo!()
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
