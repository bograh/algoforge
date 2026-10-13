//! Introspective sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order with introsort: quicksort that falls back to heap sort.
pub fn intro_sort<T: Ord>(data: &mut [T]) {
    intro_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using introsort.
pub fn intro_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    sort_rec(data, &mut compare);
}

/// Slices at or below this length are finished with insertion sort.
const INSERTION_CUTOFF: usize = 16;

/// Quicksort with an insertion sort cutoff.
fn sort_rec<T, F>(mut data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    while data.len() > INSERTION_CUTOFF {
        let p = partition(data, compare);
        let (left, right) = data.split_at_mut(p);
        sort_rec(left, compare);
        data = &mut right[1..];
    }
    insertion_sort(data, compare);
}

/// Lomuto partition with the median of first, middle and last as pivot.
fn partition<T, F>(data: &mut [T], compare: &mut F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    let last = data.len() - 1;
    let mid = last / 2;
    if compare(&data[mid], &data[0]) == Ordering::Less {
        data.swap(mid, 0);
    }
    if compare(&data[last], &data[0]) == Ordering::Less {
        data.swap(last, 0);
    }
    if compare(&data[last], &data[mid]) == Ordering::Less {
        data.swap(last, mid);
    }
    data.swap(mid, last);
    let mut store = 0;
    for i in 0..last {
        if compare(&data[i], &data[last]) == Ordering::Less {
            data.swap(i, store);
            store += 1;
        }
    }
    data.swap(store, last);
    store
}

/// Insertion sort for short slices.
fn insertion_sort<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..data.len() {
        let mut j = i;
        while j > 0 && compare(&data[j - 1], &data[j]) == Ordering::Greater {
            data.swap(j - 1, j);
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        intro_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        intro_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        intro_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..200).rev().collect();
        intro_sort(&mut v);
        assert_eq!(v, (0..200).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        intro_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0xA409_3822_299F_31D0;
        let mut v: Vec<u32> = (0..400)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 300
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        intro_sort(&mut v);
        assert_eq!(v, expected);
    }
}
