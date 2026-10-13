//! Held-Karp dynamic programming solver for the travelling salesman problem.
//!
//! The solver fixes city 0 as the start and runs a bitmask DP over the other
//! cities. `cost[mask][j]` is the cheapest path that starts at city 0, visits
//! exactly the cities in `mask`, and ends at city `j`. Each state is extended
//! by one unvisited city, and the best closing edge back to city 0 is taken
//! from the full set. The parent table is then walked backwards to recover the
//! tour.
//!
//! - Time: O(2^n * n^2)
//! - Space: O(2^n * n) for the DP table and parent pointers
//! - Limit: at most [`MAX_CITIES`] cities, to keep the table bounded

/// Largest instance accepted; the DP table holds `2^(n-1) * (n-1)` entries.
pub const MAX_CITIES: usize = 20;

/// Finds the cheapest tour that starts at city 0, visits every city once and
/// returns to city 0.
///
/// `dist[i][j]` is the cost of travelling from city `i` to city `j`, so the
/// matrix does not need to be symmetric. The result is the total cost and the
/// visiting order beginning with city 0; the return edge back to city 0 is
/// implied.
///
/// Returns `None` for an empty or non-square matrix, or when there are more
/// than [`MAX_CITIES`] cities. Entries that overflow when summed are treated
/// as missing edges, so `u64::MAX` can be used to mark a forbidden edge.
///
/// # Examples
///
/// ```
/// use algoforge::graph::held_karp_tsp::held_karp;
///
/// let dist = vec![
///     vec![0, 10, 15, 20],
///     vec![10, 0, 35, 25],
///     vec![15, 35, 0, 30],
///     vec![20, 25, 30, 0],
/// ];
/// let (cost, tour) = held_karp(&dist).unwrap();
/// assert_eq!(cost, 80);
/// assert_eq!(tour, vec![0, 2, 3, 1]);
/// ```
///
/// A forbidden edge can be expressed with `u64::MAX`:
///
/// ```
/// use algoforge::graph::held_karp_tsp::held_karp;
///
/// let blocked = u64::MAX;
/// let dist = vec![vec![0, 1, 5], vec![1, 0, blocked], vec![5, 1, 0]];
/// assert_eq!(held_karp(&dist), Some((7, vec![0, 2, 1])));
/// ```
pub fn held_karp(dist: &[Vec<u64>]) -> Option<(u64, Vec<usize>)> {
    let n = dist.len();
    if n == 0 || n > MAX_CITIES || dist.iter().any(|row| row.len() != n) {
        return None;
    }
    if n == 1 {
        return Some((0, vec![0]));
    }

    // City 0 is the fixed start, so the DP covers the other `m` cities as bits.
    let m = n - 1;
    let states = 1usize << m;
    // cost[mask * m + j]: cheapest path from city 0 that visits exactly the
    // cities in `mask` and ends at city `j + 1`.
    let mut cost: Vec<Option<u64>> = vec![None; states * m];
    let mut parent = vec![usize::MAX; states * m];
    for j in 0..m {
        cost[(1 << j) * m + j] = Some(dist[0][j + 1]);
    }

    for mask in 1..states {
        for j in 0..m {
            if mask & (1 << j) == 0 {
                continue;
            }
            let Some(current) = cost[mask * m + j] else {
                continue;
            };
            for k in 0..m {
                if mask & (1 << k) != 0 {
                    continue;
                }
                let Some(candidate) = current.checked_add(dist[j + 1][k + 1]) else {
                    continue;
                };
                let idx = (mask | (1 << k)) * m + k;
                if matches!(cost[idx], Some(old) if old <= candidate) {
                    continue;
                }
                cost[idx] = Some(candidate);
                parent[idx] = j;
            }
        }
    }

    let full = states - 1;
    let mut best: Option<(u64, usize)> = None;
    for j in 0..m {
        let Some(path) = cost[full * m + j] else {
            continue;
        };
        let Some(total) = path.checked_add(dist[j + 1][0]) else {
            continue;
        };
        if !matches!(best, Some((b, _)) if b <= total) {
            best = Some((total, j));
        }
    }

    let (total, mut j) = best?;
    let mut mask = full;
    let mut tour = Vec::with_capacity(n);
    loop {
        tour.push(j + 1);
        let prev = parent[mask * m + j];
        mask ^= 1 << j;
        if prev == usize::MAX {
            break;
        }
        j = prev;
    }
    tour.reverse();
    tour.insert(0, 0);
    Some((total, tour))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cost of visiting `order` as a closed cycle.
    fn cycle_cost(dist: &[Vec<u64>], order: &[usize]) -> u64 {
        (0..order.len())
            .map(|i| dist[order[i]][order[(i + 1) % order.len()]])
            .sum()
    }

    /// Exhaustive search over all tours starting at city 0.
    fn brute_force(dist: &[Vec<u64>]) -> u64 {
        fn go(dist: &[Vec<u64>], path: &mut Vec<usize>, used: &mut [bool], best: &mut u64) {
            if path.len() == dist.len() {
                *best = (*best).min(cycle_cost(dist, path));
                return;
            }
            for c in 1..dist.len() {
                if !used[c] {
                    used[c] = true;
                    path.push(c);
                    go(dist, path, used, best);
                    path.pop();
                    used[c] = false;
                }
            }
        }
        let mut used = vec![false; dist.len()];
        used[0] = true;
        let mut best = u64::MAX;
        go(dist, &mut vec![0], &mut used, &mut best);
        best
    }

    #[test]
    fn rejects_empty_and_non_square() {
        assert_eq!(held_karp(&[]), None);
        assert_eq!(held_karp(&[vec![0, 1], vec![1]]), None);
    }

    #[test]
    fn single_and_two_cities() {
        assert_eq!(held_karp(&[vec![0]]), Some((0, vec![0])));
        assert_eq!(held_karp(&[vec![0, 4], vec![4, 0]]), Some((8, vec![0, 1])));
    }

    #[test]
    fn finds_known_optimum() {
        let dist = vec![
            vec![0, 10, 15, 20],
            vec![10, 0, 35, 25],
            vec![15, 35, 0, 30],
            vec![20, 25, 30, 0],
        ];
        let (cost, tour) = held_karp(&dist).unwrap();
        assert_eq!(cost, 80);
        assert_eq!(tour.len(), 4);
        assert_eq!(tour[0], 0);
        assert_eq!(cycle_cost(&dist, &tour), cost);
    }

    #[test]
    fn handles_asymmetric_costs() {
        let dist = vec![vec![0, 1, 10], vec![10, 0, 1], vec![1, 10, 0]];
        let (cost, tour) = held_karp(&dist).unwrap();
        assert_eq!(cost, 3);
        assert_eq!(tour, vec![0, 1, 2]);
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_instances() {
        // Fixed-seed LCG keeps the instances deterministic.
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % 100 + 1
        };
        for n in 2..=7 {
            let mut dist = vec![vec![0u64; n]; n];
            for (i, row) in dist.iter_mut().enumerate() {
                for (j, cell) in row.iter_mut().enumerate() {
                    if i != j {
                        *cell = next();
                    }
                }
            }
            let (cost, tour) = held_karp(&dist).unwrap();
            assert_eq!(cost, brute_force(&dist), "n = {n}");
            assert_eq!(cycle_cost(&dist, &tour), cost);
        }
    }

    #[test]
    fn rejects_instances_over_the_limit() {
        let n = MAX_CITIES + 1;
        let dist = vec![vec![1u64; n]; n];
        assert_eq!(held_karp(&dist), None);
    }

    #[test]
    fn forbidden_edges_are_avoided() {
        // The only cheap cycle 0-1-2-0 is blocked, so the tour must go 0-2-1-0.
        let blocked = u64::MAX;
        let dist = vec![vec![0, 1, 5], vec![1, 0, blocked], vec![5, 1, 0]];
        let (cost, tour) = held_karp(&dist).unwrap();
        assert_eq!(cost, 5 + 1 + 1);
        assert_eq!(tour, vec![0, 2, 1]);
    }
}
