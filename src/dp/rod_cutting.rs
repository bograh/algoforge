//! Rod cutting.
//!
//! A rod of length `n` can be cut into pieces of whole lengths, and each piece
//! length has a price. The task is to choose cuts that maximize total revenue.
//!
//! The best revenue for a rod of length `len` is the best over the length of
//! its first piece: `best[len] = max over f of price[f] + best[len - f]`. Since
//! the remainder is always shorter, the table is filled by increasing length.
//! The first piece chosen at each length is stored, which lets
//! [`rod_cutting_pieces`] walk the remainders and list every piece.
//!
//! - Time: O(n^2) for a rod of length `n`
//! - Space: O(n)

/// Returns the maximum revenue from cutting a rod of `length` units.
///
/// `prices[i]` is the price of a piece of length `i + 1`. Lengths without a
/// price cannot be sold.
///
/// # Examples
///
/// ```
/// use algoforge::dp::rod_cutting::rod_cutting;
///
/// let prices = [1, 5, 8, 9, 10, 17, 17, 20, 24, 30];
/// assert_eq!(rod_cutting(&prices, 8), 22);
/// assert_eq!(rod_cutting(&prices, 10), 30);
/// ```
pub fn rod_cutting(prices: &[u64], length: usize) -> u64 {
    rod_cutting_pieces(prices, length).0
}

/// Like [`rod_cutting`], but also returns the lengths of the pieces in one optimal cutting.
///
/// `first_cut[len]` records the length of the first piece in an optimal cutting
/// of a rod of length `len`. Following the remainders recovers every piece.
///
/// # Examples
///
/// ```
/// use algoforge::dp::rod_cutting::rod_cutting_pieces;
///
/// let prices = [1, 5, 8, 9, 10, 17, 17, 20, 24, 30];
/// let (revenue, pieces) = rod_cutting_pieces(&prices, 8);
/// assert_eq!(revenue, 22);
/// assert_eq!(pieces, [2, 6]);
/// ```
pub fn rod_cutting_pieces(prices: &[u64], length: usize) -> (u64, Vec<usize>) {
    // best[len] = maximum revenue for a rod of length len.
    let mut best = vec![0u64; length + 1];
    let mut first_cut = vec![0usize; length + 1];
    for len in 1..=length {
        for first in 1..=len.min(prices.len()) {
            let candidate = prices[first - 1].saturating_add(best[len - first]);
            if candidate > best[len] {
                best[len] = candidate;
                first_cut[len] = first;
            }
        }
    }

    let mut pieces = Vec::new();
    let mut remaining = length;
    // A zero first cut means no piece earns anything; leave the rest uncut.
    while remaining > 0 && first_cut[remaining] > 0 {
        pieces.push(first_cut[remaining]);
        remaining -= first_cut[remaining];
    }
    (best[length], pieces)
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
    fn pieces_are_not_needed_for_value() {
        assert_eq!(rod_cutting(&[3], 3), 9);
    }

    #[test]
    fn pieces_sum_to_length_and_match_revenue() {
        let (revenue, pieces) = rod_cutting_pieces(&CLRS_PRICES, 8);
        assert_eq!(revenue, 22);
        assert_eq!(pieces.iter().sum::<usize>(), 8);
        let earned: u64 = pieces.iter().map(|&p| CLRS_PRICES[p - 1]).sum();
        assert_eq!(earned, revenue);
    }
}
