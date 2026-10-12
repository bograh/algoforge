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
