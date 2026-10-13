//! Subset sum.

/// Returns `true` if some subset of `values` sums exactly to `target`.
pub fn subset_sum(values: &[usize], target: usize) -> bool {
    let mut reachable = vec![false; target + 1];
    reachable[0] = true;
    for &value in values {
        // Walk sums downwards so each value is counted at most once.
        for sum in (value..=target).rev() {
            if reachable[sum - value] {
                reachable[sum] = true;
            }
        }
    }
    reachable[target]
}

/// Returns the indices of one subset of `values` that sums to `target`.
pub fn subset_sum_indices(values: &[usize], target: usize) -> Option<Vec<usize>> {
    // reachable[i][s] is true when sum `s` can be built from the first `i` values.
    let mut reachable = vec![vec![false; target + 1]; values.len() + 1];
    reachable[0][0] = true;
    for (i, &value) in values.iter().enumerate() {
        let (before, after) = reachable.split_at_mut(i + 1);
        let prev = &before[i];
        for (sum, slot) in after[0].iter_mut().enumerate() {
            *slot = prev[sum] || (sum >= value && prev[sum - value]);
        }
    }

    if !reachable[values.len()][target] {
        return None;
    }

    // Walk back: if the sum is reachable without value `i`, skip it;
    // otherwise value `i` must be part of the subset.
    let mut picked = Vec::new();
    let mut sum = target;
    for i in (0..values.len()).rev() {
        if reachable[i][sum] {
            continue;
        }
        picked.push(i);
        sum -= values[i];
    }
    picked.reverse();
    Some(picked)
}
