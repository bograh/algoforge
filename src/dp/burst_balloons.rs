//! Burst balloons.
//!
//! Given balloons with values, bursting one earns the product of its value and
//! the values of its two neighbours at that moment. The solution works backwards
//! from the last balloon burst: for every interval, pick the balloon that is
//! burst last inside it, so its neighbours are the interval's two boundaries.
//!
//! - Time: O(n^3)
//! - Space: O(n^2) for the interval table
//! - Overflow: uses checked arithmetic and returns `None` instead of wrapping
/// Returns the maximum number of coins that can be collected by bursting every balloon.
///
/// # Examples
///
/// ```
/// use algoforge::dp::burst_balloons::max_coins;
///
/// assert_eq!(max_coins(&[3, 1, 5, 8]), Some(167));
/// assert_eq!(max_coins(&[]), Some(0));
/// ```
///
/// Returns `None` if the total would not fit in a `u64`.
///
/// Bursting balloon `i` earns `left * value[i] * right`, where `left` and `right` are
/// the neighbours still present at that moment (missing neighbours count as 1).
pub fn max_coins(balloons: &[u64]) -> Option<u64> {
    // Pad both ends with a virtual balloon worth 1.
    let mut values = Vec::with_capacity(balloons.len() + 2);
    values.push(1);
    values.extend_from_slice(balloons);
    values.push(1);
    let m = values.len();

    // best[l][r] is the maximum coins from bursting everything strictly between l and r,
    // where l and r are the balloons that stay until the end.
    let mut best = vec![vec![0u64; m]; m];
    for len in 2..m {
        for l in 0..m - len {
            let r = l + len;
            for k in l + 1..r {
                let product = values[l].checked_mul(values[k])?.checked_mul(values[r])?;
                let coins = best[l][k].checked_add(best[k][r])?.checked_add(product)?;
                best[l][r] = best[l][r].max(coins);
            }
        }
    }
    Some(best[0][m - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tries every burst order, which is exponential but fine for tiny inputs.
    fn brute(balloons: &[u64]) -> u64 {
        if balloons.is_empty() {
            return 0;
        }
        let mut best = 0;
        for i in 0..balloons.len() {
            let left = if i == 0 { 1 } else { balloons[i - 1] };
            let right = balloons.get(i + 1).copied().unwrap_or(1);
            let mut rest = balloons.to_vec();
            rest.remove(i);
            best = best.max(left * balloons[i] * right + brute(&rest));
        }
        best
    }

    #[test]
    fn empty_and_single() {
        assert_eq!(max_coins(&[]), Some(0));
        assert_eq!(max_coins(&[7]), Some(7));
    }

    #[test]
    fn two_balloons() {
        assert_eq!(max_coins(&[1, 5]), Some(10));
    }

    #[test]
    fn classic_example() {
        assert_eq!(max_coins(&[3, 1, 5, 8]), Some(167));
    }

    #[test]
    fn zeros_earn_nothing() {
        assert_eq!(max_coins(&[0, 0, 0]), Some(0));
    }

    #[test]
    fn matches_brute_force_on_small_inputs() {
        let mut state: u64 = 42;
        for len in 0..=6 {
            let balloons: Vec<u64> = (0..len)
                .map(|_| {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    (state >> 33) % 10
                })
                .collect();
            assert_eq!(max_coins(&balloons), Some(brute(&balloons)), "{balloons:?}");
        }
    }

    #[test]
    fn overflow_is_reported_as_none() {
        assert_eq!(max_coins(&[u64::MAX, u64::MAX]), None);
    }
}
