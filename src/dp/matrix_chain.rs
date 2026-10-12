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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_or_one_matrix_costs_nothing() {
        assert_eq!(matrix_chain_min_cost(&[]), 0);
        assert_eq!(matrix_chain_min_cost(&[4]), 0);
        assert_eq!(matrix_chain_min_cost(&[4, 5]), 0);
    }

    #[test]
    fn two_matrices_cost_their_product() {
        // (10 x 20) * (20 x 30) takes 10 * 20 * 30 = 6000 multiplications.
        assert_eq!(matrix_chain_min_cost(&[10, 20, 30]), 6000);
    }

    #[test]
    fn clrs_example_costs_15125() {
        let dims = [30, 35, 15, 5, 10, 20, 25];
        assert_eq!(matrix_chain_min_cost(&dims), 15_125);
    }

    #[test]
    fn grouping_changes_cost() {
        // (A1 A2) A3 costs 10*100*5 + 10*5*50 = 7500, A1 (A2 A3) costs 100*5*50 + 10*100*50 = 75000.
        assert_eq!(matrix_chain_min_cost(&[10, 100, 5, 50]), 7500);
    }

    #[test]
    fn parenthesization_matches_cost() {
        let dims = [30, 35, 15, 5, 10, 20, 25];
        let (cost, _) = matrix_chain_parenthesization(&dims);
        assert_eq!(cost, 15_125);
    }
}
