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
