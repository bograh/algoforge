//! Comb sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by comparing elements a shrinking gap apart.
pub fn comb_sort<T: Ord>(data: &mut [T]) {
    comb_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using comb sort.
pub fn comb_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut gap = n;
    let mut swapped = true;
    while gap > 1 || swapped {
        gap = (gap * 10 / 13).max(1);
        swapped = false;
        for i in 0..n.saturating_sub(gap) {
            if compare(&data[i], &data[i + gap]) == Ordering::Greater {
                data.swap(i, i + gap);
                swapped = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        comb_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        comb_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        comb_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        comb_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        comb_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x510E_527F_ADE6_82D1;
        let mut v: Vec<u32> = (0..300)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 500
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        comb_sort(&mut v);
        assert_eq!(v, expected);
    }
}
