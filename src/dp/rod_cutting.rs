//! Rod cutting.

/// Returns the maximum revenue from cutting a rod of `length` units.
///
/// `prices[i]` is the price of a piece of length `i + 1`. Lengths without a
/// price cannot be sold.
pub fn rod_cutting(prices: &[u64], length: usize) -> u64 {
    // best[len] = maximum revenue for a rod of length len.
    let mut best = vec![0u64; length + 1];
    for len in 1..=length {
        for first in 1..=len.min(prices.len()) {
            let candidate = prices[first - 1].saturating_add(best[len - first]);
            best[len] = best[len].max(candidate);
        }
    }
    best[length]
}

/// Like [`rod_cutting`], but also returns the lengths of the pieces in one optimal cutting.
pub fn rod_cutting_pieces(_prices: &[u64], _length: usize) -> (u64, Vec<usize>) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLRS_PRICES: [u64; 10] = [1, 5, 8, 9, 10, 17, 17, 20, 24, 30];

    #[test]
    fn zero_length_earns_nothing() {
        assert_eq!(rod_cutting(&CLRS_PRICES, 0), 0);
        assert_eq!(rod_cutting(&[], 0), 0);
    }

    #[test]
    fn no_prices_earns_nothing() {
        assert_eq!(rod_cutting(&[], 5), 0);
    }

    #[test]
    fn clrs_small_lengths() {
        // Length 4: two pieces of length 2 earn 5 + 5 = 10, beating a whole 9.
        assert_eq!(rod_cutting(&CLRS_PRICES, 4), 10);
        // Length 8: a piece of length 2 and one of length 6 earn 5 + 17 = 22.
        assert_eq!(rod_cutting(&CLRS_PRICES, 8), 22);
    }

    #[test]
    fn clrs_length_ten() {
        assert_eq!(rod_cutting(&CLRS_PRICES, 10), 30);
    }

    #[test]
    fn lengths_beyond_price_list_can_still_be_cut() {
        // Only pieces of length 1 and 2 are sold; a rod of 5 is 2 + 2 + 1.
        assert_eq!(rod_cutting(&[1, 5], 5), 11);
    }

    #[test]
    fn single_price_repeats_the_piece() {
        assert_eq!(rod_cutting(&[3], 3), 9);
    }
}
