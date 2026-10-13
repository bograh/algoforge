//! Subset sum.
//!
//! Given non-negative integers, decides whether some subset sums exactly to a
//! target. A one-dimensional table `reachable[s]` records which sums can be
//! built so far. Each value is applied by walking the sums from high to low,
//! so every value contributes at most once.
//!
//! [`subset_sum_indices`] keeps the full table per prefix of values so it can
//! walk back and report which indices form a valid subset.
//!
//! - Time: O(n * target) for both functions
//! - Space: O(target) for [`subset_sum`], O(n * target) for [`subset_sum_indices`]
//! - Values larger than the target are ignored

/// Returns `true` if some subset of `values` sums exactly to `target`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::subset_sum::subset_sum;
///
/// assert!(subset_sum(&[3, 34, 4, 12, 5, 2], 9));
/// assert!(!subset_sum(&[3, 34, 4], 1));
/// ```
pub fn subset_sum(values: &[usize], target: usize) -> bool {
    if target == 0 {
        return true;
    }
    let mut reachable = vec![false; target + 1];
    reachable[0] = true;
    for &value in values {
        // Items larger than the target can never be part of a solution.
        if value > target {
            continue;
        }
        // Walk sums downwards so each value is counted at most once.
        for sum in (value..=target).rev() {
            if reachable[sum - value] {
                reachable[sum] = true;
            }
        }
        if reachable[target] {
            return true;
        }
    }
    reachable[target]
}

/// Returns the indices of one subset of `values` that sums to `target`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::subset_sum::subset_sum_indices;
///
/// let values = [3, 34, 4, 12, 5, 2];
/// let picked = subset_sum_indices(&values, 9).unwrap();
/// let total: usize = picked.iter().map(|&i| values[i]).sum();
/// assert_eq!(total, 9);
/// ```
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input() {
        assert!(subset_sum(&[], 0));
        assert!(!subset_sum(&[], 5));
        assert_eq!(subset_sum_indices(&[], 0), Some(vec![]));
        assert_eq!(subset_sum_indices(&[], 3), None);
    }

    #[test]
    fn zero_target_is_always_reachable() {
        assert!(subset_sum(&[4, 9, 2], 0));
        assert_eq!(subset_sum_indices(&[4, 9, 2], 0), Some(vec![]));
    }

    #[test]
    fn finds_exact_sums() {
        let values = [3, 34, 4, 12, 5, 2];
        assert!(subset_sum(&values, 9));
        assert!(subset_sum(&values, 26));
        assert!(!subset_sum(&values, 1));
        assert!(!subset_sum(&values, 100));
    }

    #[test]
    fn skips_oversized_items_without_overflow() {
        assert!(subset_sum(&[usize::MAX, 5], 5));
        assert!(!subset_sum(&[100], 5));
    }

    #[test]
    fn each_value_used_at_most_once() {
        // Only one 7 exists, so 14 is not reachable.
        assert!(!subset_sum(&[7], 14));
        assert!(subset_sum(&[7, 7], 14));
    }

    #[test]
    fn indices_sum_to_target() {
        let values = [3, 34, 4, 12, 5, 2];
        let picked = subset_sum_indices(&values, 9).expect("9 is reachable");
        let total: usize = picked.iter().map(|&i| values[i]).sum();
        assert_eq!(total, 9);
        let mut unique = picked.clone();
        unique.dedup();
        assert_eq!(unique, picked);
    }
}
