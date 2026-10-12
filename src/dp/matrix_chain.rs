//! Matrix chain multiplication.

/// Returns the fewest scalar multiplications needed to multiply the chain.
///
/// `dims` lists the dimensions so that matrix `i` has size `dims[i] x dims[i + 1]`.
/// Chains of zero or one matrix cost nothing.
pub fn matrix_chain_min_cost(dims: &[u64]) -> u64 {
    if dims.len() < 3 {
        return 0;
    }
    let n = dims.len() - 1;
    // cost[i][j] = fewest multiplications for matrices i..=j.
    let mut cost = vec![vec![0u64; n]; n];
    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            cost[i][j] = (i..j)
                .map(|k| {
                    let join = dims[i]
                        .saturating_mul(dims[k + 1])
                        .saturating_mul(dims[j + 1]);
                    cost[i][k]
                        .saturating_add(cost[k + 1][j])
                        .saturating_add(join)
                })
                .min()
                .unwrap_or(0);
        }
    }
    cost[0][n - 1]
}

/// Like [`matrix_chain_min_cost`], but also returns the optimal parenthesization
/// with matrices named `A1`, `A2`, and so on.
pub fn matrix_chain_parenthesization(_dims: &[u64]) -> (u64, String) {
    todo!()
}
