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
