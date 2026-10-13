//! Partition into equal subsets.
//!
//! A multiset can be split into two equal-sum halves exactly when some subset
//! sums to half of the total. The check is therefore a subset sum query on
//! `total / 2`, answered with a one-dimensional table of reachable sums that is
//! updated once per element, walking sums from high to low so each element is
//! used at most once.
//!
//! Cheap rejections run first: an odd total, or an element larger than half the
//! total, can never be split.
//!
//! - Time: O(n * total) worst case
//! - Space: O(total) for the table
//! - Totals are summed in `u128`; a half that does not fit `usize` is rejected

/// Returns `true` if `nums` can be split into two groups with equal sums.
///
/// # Examples
///
/// ```
/// use algoforge::dp::partition_equal_subset::can_partition;
///
/// assert!(can_partition(&[1, 5, 11, 5]));
/// assert!(!can_partition(&[1, 2, 3, 5]));
/// ```
pub fn can_partition(nums: &[usize]) -> bool {
    // Sum in u128 so the total itself cannot overflow.
    let total: u128 = nums.iter().map(|&n| n as u128).sum();
    if total % 2 == 1 {
        return false;
    }
    // The table is indexed by sums up to half the total, which must fit in usize.
    let Ok(half) = usize::try_from(total / 2) else {
        return false;
    };
    // An element larger than half the total cannot fit in either group.
    if nums.iter().any(|&n| n > half) {
        return false;
    }
    // reachable[s] is true when some group of the processed numbers sums to `s`.
    let mut reachable = vec![false; half + 1];
    reachable[0] = true;
    for &num in nums {
        if num == 0 {
            continue;
        }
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

    #[test]
    fn oversized_element_is_rejected() {
        // 100 cannot fit in either half of a total of 106.
        assert!(!can_partition(&[100, 3, 3]));
    }

    #[test]
    fn total_beyond_usize_does_not_overflow() {
        assert!(!can_partition(&[usize::MAX, usize::MAX, 1]));
        assert!(!can_partition(&[usize::MAX, 1]));
    }
}
