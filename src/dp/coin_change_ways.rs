//! Coin change: counting ways.

/// Returns the number of distinct multisets of `coins` that sum to `amount`.
///
/// Coins may be used any number of times, and the order of coins does not matter.
/// Zero-value coins are ignored, and the count saturates at `u64::MAX`.
pub fn coin_change_ways(coins: &[usize], amount: usize) -> u64 {
    // ways[a] = number of combinations of the coins processed so far that sum to a.
    let mut ways = vec![0u64; amount + 1];
    ways[0] = 1;
    for &coin in coins {
        if coin == 0 {
            continue;
        }
        // Forward sweep allows the same coin to be reused.
        for a in coin..=amount {
            ways[a] = ways[a].saturating_add(ways[a - coin]);
        }
    }
    ways[amount]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_amount_has_one_way() {
        assert_eq!(coin_change_ways(&[1, 2, 5], 0), 1);
        assert_eq!(coin_change_ways(&[], 0), 1);
    }

    #[test]
    fn no_coins_cannot_make_positive_amount() {
        assert_eq!(coin_change_ways(&[], 3), 0);
    }

    #[test]
    fn small_case_counts_combinations() {
        // 5, 2+2+1, 2+1+1+1 and 1+1+1+1+1.
        assert_eq!(coin_change_ways(&[1, 2, 5], 5), 4);
    }

    #[test]
    fn order_of_coins_does_not_multiply_ways() {
        assert_eq!(coin_change_ways(&[2, 5, 3, 6], 10), 5);
        assert_eq!(coin_change_ways(&[6, 3, 5, 2], 10), 5);
    }

    #[test]
    fn uk_coins_for_200_pence() {
        let coins = [1, 2, 5, 10, 20, 50, 100, 200];
        assert_eq!(coin_change_ways(&coins, 200), 73_682);
    }

    #[test]
    fn zero_coin_does_not_inflate_count() {
        assert_eq!(coin_change_ways(&[0, 1, 2], 2), 2);
    }
}
