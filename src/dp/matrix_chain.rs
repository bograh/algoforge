//! Matrix chain multiplication.

/// Returns the fewest scalar multiplications needed to multiply the chain.
///
/// `dims` lists the dimensions so that matrix `i` has size `dims[i] x dims[i + 1]`.
/// Chains of zero or one matrix cost nothing.
pub fn matrix_chain_min_cost(dims: &[u64]) -> u64 {
    matrix_chain_parenthesization(dims).0
}

/// Like [`matrix_chain_min_cost`], but also returns the optimal parenthesization
/// with matrices named `A1`, `A2`, and so on.
///
/// `split[i][j]` records the last matrix of the left group when matrices `i..=j`
/// are split optimally, which is enough to print the order.
pub fn matrix_chain_parenthesization(dims: &[u64]) -> (u64, String) {
    if dims.len() < 3 {
        let text = if dims.len() == 2 {
            "A1".to_string()
        } else {
            String::new()
        };
        return (0, text);
    }
    let n = dims.len() - 1;
    let mut cost = vec![vec![0u64; n]; n];
    let mut split = vec![vec![0usize; n]; n];
    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            let (best_k, best_cost) = (i..j)
                .map(|k| {
                    let join = dims[i]
                        .saturating_mul(dims[k + 1])
                        .saturating_mul(dims[j + 1]);
                    let total = cost[i][k]
                        .saturating_add(cost[k + 1][j])
                        .saturating_add(join);
                    (k, total)
                })
                .min_by_key(|&(_, total)| total)
                .unwrap_or((i, 0));
            cost[i][j] = best_cost;
            split[i][j] = best_k;
        }
    }

    let mut text = String::new();
    write_order(&split, 0, n - 1, &mut text);
    (cost[0][n - 1], text)
}

/// Appends the parenthesized order of matrices `i..=j` to `out`.
fn write_order(split: &[Vec<usize>], i: usize, j: usize, out: &mut String) {
    if i == j {
        out.push_str(&format!("A{}", i + 1));
        return;
    }
    out.push('(');
    let k = split[i][j];
    write_order(split, i, k, out);
    write_order(split, k + 1, j, out);
    out.push(')');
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

    #[test]
    fn prints_clrs_order() {
        let dims = [30, 35, 15, 5, 10, 20, 25];
        let (_, order) = matrix_chain_parenthesization(&dims);
        assert_eq!(order, "((A1(A2A3))((A4A5)A6))");
    }
}
