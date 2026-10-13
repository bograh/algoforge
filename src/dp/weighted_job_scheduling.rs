//! Weighted job scheduling.
//!
//! Picks a set of non-overlapping jobs that maximises total weight. Jobs are sorted
//! by finish time, so the best total for the first `k` jobs either skips job `k` or
//! takes it together with the best total over the jobs that finish before it starts.
//! A binary search finds that cut-off point, which is what makes the DP fast.
//!
//! - Time: O(n log n), dominated by the sort and the binary searches
//! - Space: O(n)
/// Returns the greatest total weight of pairwise non-overlapping jobs, and one set of
/// those jobs as indices into `jobs`, in order of start time.
///
/// Each job is `(start, end, weight)` and occupies the half-open interval `[start, end)`.
/// Jobs with `start >= end` occupy no time and are ignored.
/// Returns the greatest total weight of pairwise non-overlapping jobs, and one set of
/// those jobs as indices into `jobs`, in order of start time.
///
/// Each job is `(start, end, weight)` and occupies the half-open interval `[start, end)`.
/// Jobs with `start >= end` occupy no time and are ignored.
///
/// # Examples
///
/// ```
/// use algoforge::dp::weighted_job_scheduling::max_weight_schedule;
///
/// let jobs = [(1, 4, 3), (3, 6, 4), (5, 8, 2)];
/// let (total, chosen) = max_weight_schedule(&jobs);
/// assert_eq!(total, 5);
/// assert_eq!(chosen, [0, 2]);
/// ```
pub fn max_weight_schedule(jobs: &[(u64, u64, u64)]) -> (u64, Vec<usize>) {
    // Only jobs with a real duration take part; sort them by finish time.
    let mut order: Vec<usize> = (0..jobs.len()).filter(|&i| jobs[i].0 < jobs[i].1).collect();
    order.sort_by_key(|&i| jobs[i].1);
    let ends: Vec<u64> = order.iter().map(|&i| jobs[i].1).collect();
    let n = order.len();

    // best[k] is the greatest weight using only the first k jobs in finish order.
    // took[k] records whether the k-th job is part of that best selection.
    // compatible[k - 1] is how many earlier jobs finish before job k - 1 starts.
    let mut best = vec![0u64; n + 1];
    let mut took = vec![false; n + 1];
    let mut compatible = vec![0usize; n];
    for k in 0..n {
        let (start, _, weight) = jobs[order[k]];
        compatible[k] = ends.partition_point(|&end| end <= start);
        let with_job = weight + best[compatible[k]];
        if with_job > best[k] {
            best[k + 1] = with_job;
            took[k + 1] = true;
        } else {
            best[k + 1] = best[k];
        }
    }

    // Walk back through the decisions to recover the chosen jobs.
    let mut chosen = Vec::new();
    let mut k = n;
    while k > 0 {
        if took[k] {
            chosen.push(order[k - 1]);
            k = compatible[k - 1];
        } else {
            k -= 1;
        }
    }
    chosen.reverse();
    (best[n], chosen)
}

/// Returns the greatest total weight of pairwise non-overlapping jobs.
///
/// Each job is `(start, end, weight)` and occupies the half-open interval `[start, end)`.
/// Jobs with `start >= end` occupy no time and are ignored.
///
/// # Examples
///
/// ```
/// use algoforge::dp::weighted_job_scheduling::max_weight;
///
/// assert_eq!(max_weight(&[(1, 2, 50), (2, 100, 200)]), 250);
/// ```
pub fn max_weight(jobs: &[(u64, u64, u64)]) -> u64 {
    max_weight_schedule(jobs).0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tries every subset of jobs, which is exponential but fine for tiny inputs.
    fn brute(jobs: &[(u64, u64, u64)]) -> u64 {
        let mut best = 0;
        for mask in 0u32..(1 << jobs.len()) {
            let picked: Vec<(u64, u64, u64)> = (0..jobs.len())
                .filter(|&i| mask & (1 << i) != 0)
                .map(|i| jobs[i])
                .collect();
            let disjoint = picked
                .iter()
                .enumerate()
                .all(|(a, x)| picked[a + 1..].iter().all(|y| x.1 <= y.0 || y.1 <= x.0));
            if disjoint {
                best = best.max(picked.iter().map(|j| j.2).sum());
            }
        }
        best
    }

    #[test]
    fn empty_input() {
        assert_eq!(max_weight(&[]), 0);
        assert_eq!(max_weight_schedule(&[]), (0, vec![]));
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

    #[test]
    fn schedule_is_disjoint_and_totals_the_best_weight() {
        let jobs = [(1, 4, 3), (3, 6, 4), (5, 8, 2), (0, 2, 9), (7, 9, 1)];
        let (total, chosen) = max_weight_schedule(&jobs);
        assert_eq!(total, brute(&jobs));
        let weight: u64 = chosen.iter().map(|&i| jobs[i].2).sum();
        assert_eq!(weight, total);
        for pair in chosen.windows(2) {
            assert!(jobs[pair[0]].1 <= jobs[pair[1]].0);
        }
    }

    #[test]
    fn empty_intervals_are_ignored() {
        assert_eq!(max_weight(&[(4, 4, 100), (1, 3, 2)]), 2);
        assert_eq!(max_weight(&[(5, 1, 100)]), 0);
    }
}
