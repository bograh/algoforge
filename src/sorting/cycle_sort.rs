//! Cycle sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by rotating each element straight into its final place.
pub fn cycle_sort<T: Ord>(data: &mut [T]) {
    cycle_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using cycle sort.
pub fn cycle_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    for cycle_start in 0..n - 1 {
        loop {
            // The element at cycle_start belongs at the position equal to the number
            // of smaller elements in the rest of the slice, after its own position.
            let mut pos = cycle_start;
            for i in (cycle_start + 1)..n {
                if compare(&data[i], &data[cycle_start]) == Ordering::Less {
                    pos += 1;
                }
            }
            if pos == cycle_start {
                break;
            }
            // Step past duplicates so equal elements keep their relative places.
            while pos < n && compare(&data[cycle_start], &data[pos]) == Ordering::Equal {
                pos += 1;
            }
            data.swap(cycle_start, pos);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        cycle_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        cycle_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        cycle_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        cycle_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        cycle_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0xB7E1_5162_8AED_2A6B;
        let mut v: Vec<u32> = (0..200)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 60
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        cycle_sort(&mut v);
        assert_eq!(v, expected);
    }
}
