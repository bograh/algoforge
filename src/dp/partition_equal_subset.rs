//! Partition into equal subsets.

/// Returns `true` if `nums` can be split into two groups with equal sums.
pub fn can_partition(nums: &[usize]) -> bool {
    let total: usize = nums.iter().sum();
    if total % 2 == 1 {
        return false;
    }
    let half = total / 2;
    // reachable[s] is true when some group of the processed numbers sums to `s`.
    let mut reachable = vec![false; half + 1];
    reachable[0] = true;
    for &num in nums {
        for sum in (num..=half).rev() {
            if reachable[sum - num] {
                reachable[sum] = true;
            }
        }
    }
    reachable[half]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_single() {
        assert!(can_partition(&[]));
        assert!(!can_partition(&[2]));
        assert!(can_partition(&[0]));
    }

    #[test]
    fn odd_total_is_rejected() {
        assert!(!can_partition(&[1, 2, 4]));
        assert!(!can_partition(&[7, 3, 1]));
    }

    #[test]
    fn classic_splits() {
        assert!(can_partition(&[1, 5, 11, 5]));
        assert!(!can_partition(&[1, 2, 3, 5]));
    }

    #[test]
    fn duplicates_split_evenly() {
        assert!(can_partition(&[3, 3, 3, 3]));
        assert!(!can_partition(&[3, 3, 3]));
    }

    #[test]
    fn two_equal_values() {
        assert!(can_partition(&[9, 9]));
        assert!(!can_partition(&[9, 8]));
    }
}
