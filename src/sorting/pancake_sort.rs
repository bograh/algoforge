//! Pancake sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using only prefix reversals ("flips").
pub fn pancake_sort<T: Ord>(data: &mut [T]) {
    pancake_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using pancake sort.
pub fn pancake_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let mut size = data.len();
    while size > 1 {
        let max_index = (1..size).fold(0, |best, i| {
            if compare(&data[i], &data[best]) == Ordering::Greater {
                i
            } else {
                best
            }
        });
        if max_index != size - 1 {
            // Flip the maximum to the front, then flip it down to the end of the unsorted part.
            if max_index != 0 {
                data[..=max_index].reverse();
            }
            data[..size].reverse();
        }
        size -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        pancake_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        pancake_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        pancake_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        pancake_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        pancake_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x243F_6A88_85A3_08D3;
        let mut v: Vec<u32> = (0..120)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 70
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        pancake_sort(&mut v);
        assert_eq!(v, expected);
    }
}
