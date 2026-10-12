//! Three-way quicksort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using three-way partitioning.
pub fn three_way_quick_sort<T: Ord>(data: &mut [T]) {
    three_way_quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using three-way quicksort.
pub fn three_way_quick_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    three_way_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn three_way_rec<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    if data.len() < 2 {
        return;
    }
    let last = data.len() - 1;
    data.swap(last / 2, last);

    // Invariant: [..lt] < pivot, [lt..i] == pivot, [i..gt] unknown, [gt..last] > pivot.
    // The pivot itself stays at `last` while the loop runs.
    let (mut lt, mut i, mut gt) = (0, 0, last);
    while i < gt {
        match compare(&data[i], &data[last]) {
            Ordering::Less => {
                data.swap(lt, i);
                lt += 1;
                i += 1;
            }
            Ordering::Equal => i += 1,
            Ordering::Greater => {
                gt -= 1;
                data.swap(i, gt);
            }
        }
    }
    // Move the pivot into the equal block, then recurse on the two outer blocks.
    data.swap(gt, last);
    let (left, rest) = data.split_at_mut(lt);
    let right = &mut rest[gt - lt + 1..];
    three_way_rec(left, compare);
    three_way_rec(right, compare);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        three_way_quick_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        three_way_quick_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        three_way_quick_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        three_way_quick_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        three_way_quick_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn many_equal_keys_are_sorted() {
        let mut v: Vec<u8> = (0..300).map(|i| (i % 3) as u8).collect();
        three_way_quick_sort(&mut v);
        assert!(v.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(v.iter().filter(|&&x| x == 2).count(), 100);
    }
}
