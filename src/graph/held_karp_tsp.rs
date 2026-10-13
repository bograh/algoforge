//! Held-Karp dynamic programming solver for the travelling salesman problem.

/// Finds the cheapest tour that starts at city 0, visits every city once and
/// returns to city 0.
pub fn held_karp(dist: &[Vec<u64>]) -> Option<(u64, Vec<usize>)> {
    let n = dist.len();
    if n == 0 || dist.iter().any(|row| row.len() != n) {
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
