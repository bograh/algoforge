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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input() {
        assert_eq!(max_weight(&[]), 0);
    }

    #[test]
    fn single_job() {
        assert_eq!(max_weight(&[(0, 3, 5)]), 5);
    }

    #[test]
    fn overlapping_jobs_pick_the_heavier_one() {
        assert_eq!(max_weight(&[(0, 3, 5), (2, 4, 6)]), 6);
    }

    #[test]
    fn touching_jobs_do_not_overlap() {
        // [0, 2) and [2, 4) share only an endpoint, so both fit.
        assert_eq!(max_weight(&[(0, 2, 3), (2, 4, 4)]), 7);
    }

    #[test]
    fn classic_example() {
        let jobs = [(1, 2, 50), (3, 5, 20), (6, 19, 100), (2, 100, 200)];
        assert_eq!(max_weight(&jobs), 250);
    }

    #[test]
    fn input_order_does_not_matter() {
        let forward = [(1, 4, 3), (3, 6, 4), (5, 8, 2), (0, 2, 9)];
        let mut reversed = forward;
        reversed.reverse();
        assert_eq!(max_weight(&forward), max_weight(&reversed));
    }
}
