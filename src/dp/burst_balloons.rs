//! Burst balloons.

/// Returns the maximum number of coins that can be collected by bursting every balloon.
///
/// Bursting balloon `i` earns `left * value[i] * right`, where `left` and `right` are
/// the neighbours still present at that moment (missing neighbours count as 1).
pub fn max_coins(balloons: &[u64]) -> u64 {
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
                let coins = best[l][k] + best[k][r] + values[l] * values[k] * values[r];
                best[l][r] = best[l][r].max(coins);
            }
        }
    }
    best[0][m - 1]
}
