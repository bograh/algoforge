//! Hungarian assignment.
//!
//! Given an `n x m` cost matrix with `n <= m`, choose one distinct column per row
//! so that the total cost is minimal. The Hungarian (Kuhn-Munkres) method adds a
//! potential to each row and column, which keeps all reduced costs non-negative.
//! Rows are added one at a time, each by a Dijkstra-like search for a cheapest
//! augmenting path over reduced costs; potentials are then updated.
//!
//! Costs are `i64`; the potentials stay within a few times the largest cost
//! magnitude, so the arithmetic does not overflow for realistic inputs.
//!
//! - Time: O(n^2 m)
//! - Space: O(n + m)
const INF: i64 = i64::MAX / 4;

/// Returns the minimum total cost of assigning each row of `cost` to a distinct
/// column, and the column chosen for each row. Returns `None` for ragged matrices or
/// when there are more rows than columns.
///
/// # Examples
///
/// ```
/// use algoforge::graph::hungarian::hungarian;
///
/// let cost = vec![vec![4, 2], vec![3, 9]];
/// assert_eq!(hungarian(&cost), Some((5, vec![1, 0])));
/// ```
pub fn hungarian(cost: &[Vec<i64>]) -> Option<(i64, Vec<usize>)> {
    let n = cost.len();
    if n == 0 {
        return Some((0, Vec::new()));
    }
    let m = cost[0].len();
    if n > m || cost.iter().any(|row| row.len() != m) {
        return None;
    }
    // Potentials u (rows) and v (columns), 1-based; p[j] is the row matched to
    // column j (0 = none), and way[j] records the predecessor on the search tree.
    let mut u = vec![0i64; n + 1];
    let mut v = vec![0i64; m + 1];
    let mut p = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let mut minv = vec![INF; m + 1];
        let mut used = vec![false; m + 1];
        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = INF;
            let mut j1 = 0;
            for j in 1..=m {
                if !used[j] {
                    let cur = cost[i0 - 1][j - 1] - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=m {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        // Flip the augmenting path back to the start.
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut assignment = vec![0; n];
    for (j, &row) in p.iter().enumerate().skip(1) {
        if row != 0 {
            assignment[row - 1] = j - 1;
        }
    }
    let total = assignment
        .iter()
        .enumerate()
        .map(|(i, &j)| cost[i][j])
        .sum();
    Some((total, assignment))
}

/// Returns the maximum total weight of an assignment of rows to distinct columns,
/// and the column chosen for each row. Same shape rules as [`hungarian`].
///
/// # Examples
///
/// ```
/// use algoforge::graph::hungarian::max_weight_assignment;
///
/// let w = vec![vec![1, 9], vec![8, 2]];
/// assert_eq!(max_weight_assignment(&w), Some((17, vec![1, 0])));
/// ```
pub fn max_weight_assignment(weights: &[Vec<i64>]) -> Option<(i64, Vec<usize>)> {
    let negated: Vec<Vec<i64>> = weights
        .iter()
        .map(|row| row.iter().map(|w| -w).collect())
        .collect();
    let (total, assign) = hungarian(&negated)?;
    Some((-total, assign))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exhaustive minimum over all injective row-to-column maps (for square matrices).
    fn brute(cost: &[Vec<i64>]) -> i64 {
        fn go(cost: &[Vec<i64>], row: usize, used: &mut Vec<bool>) -> i64 {
            if row == cost.len() {
                return 0;
            }
            let mut best = i64::MAX;
            for j in 0..cost.len() {
                if !used[j] {
                    used[j] = true;
                    best = best.min(cost[row][j] + go(cost, row + 1, used));
                    used[j] = false;
                }
            }
            best
        }
        go(cost, 0, &mut vec![false; cost.len()])
    }

    #[test]
    fn classic_three_by_three() {
        let cost = vec![vec![4, 1, 3], vec![2, 0, 5], vec![3, 2, 2]];
        let (total, assign) = hungarian(&cost).expect("valid matrix");
        assert_eq!(total, 5);
        assert_eq!(assign.len(), 3);
        let mut cols = assign.clone();
        cols.sort();
        assert_eq!(cols, [0, 1, 2]);
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_square_matrices() {
        let mut seed: u64 = 7;
        for _ in 0..100 {
            let n = 1 + (seed as usize % 5);
            let cost: Vec<Vec<i64>> = (0..n)
                .map(|_| {
                    (0..n)
                        .map(|_| {
                            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                            ((seed >> 33) % 50) as i64 - 10
                        })
                        .collect()
                })
                .collect();
            let (total, assign) = hungarian(&cost).expect("valid matrix");
            assert_eq!(total, brute(&cost), "cost = {cost:?}");
            let recomputed: i64 = assign.iter().enumerate().map(|(i, &j)| cost[i][j]).sum();
            assert_eq!(recomputed, total);
        }
    }

    #[test]
    fn rectangular_matrix_with_fewer_rows() {
        let cost = vec![vec![1, 2, 3], vec![1, 0, 9]];
        let (total, assign) = hungarian(&cost).expect("valid matrix");
        assert_eq!(total, 1);
        assert_eq!(assign, [0, 1]);
    }

    #[test]
    fn invalid_shapes_return_none() {
        assert_eq!(hungarian(&[vec![1], vec![2], vec![3]]), None);
        assert_eq!(hungarian(&[vec![1, 2], vec![3]]), None);
        assert_eq!(hungarian(&[]), Some((0, vec![])));
    }
    #[test]
    fn max_weight_prefers_large_entries() {
        let w = vec![vec![1, 9], vec![8, 2]];
        assert_eq!(max_weight_assignment(&w), Some((17, vec![1, 0])));
        assert_eq!(max_weight_assignment(&[vec![1], vec![2]]), None);
    }
}
