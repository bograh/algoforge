//! Weighted job scheduling.

/// Returns the greatest total weight of pairwise non-overlapping jobs.
///
/// Each job is `(start, end, weight)` and occupies the half-open interval `[start, end)`.
/// Jobs must have `start < end`.
pub fn max_weight(jobs: &[(u64, u64, u64)]) -> u64 {
    // Sort by finish time so every job that can precede a given job comes before it.
    let mut order: Vec<usize> = (0..jobs.len()).collect();
    order.sort_by_key(|&i| jobs[i].1);
    let ends: Vec<u64> = order.iter().map(|&i| jobs[i].1).collect();

    // best[k] is the greatest weight using only the first k jobs in finish order.
    let mut best = vec![0u64; jobs.len() + 1];
    for (k, &i) in order.iter().enumerate() {
        let (start, _, weight) = jobs[i];
        // The jobs that finish by the time this one starts are all compatible with it.
        let compatible = ends.partition_point(|&end| end <= start);
        best[k + 1] = best[k].max(weight + best[compatible]);
    }
    best[jobs.len()]
}
