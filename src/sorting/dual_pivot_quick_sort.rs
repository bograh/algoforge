//! Dual-pivot quicksort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using dual-pivot quicksort.
pub fn dual_pivot_quick_sort<T: Ord>(data: &mut [T]) {
    dual_pivot_quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using dual-pivot quicksort.
pub fn dual_pivot_quick_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    dual_pivot_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn dual_pivot_rec<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    let last = n - 1;
    if compare(&data[0], &data[last]) == Ordering::Greater {
        data.swap(0, last);
    }
    // The two pivots are data[0] (p1, smaller) and data[last] (p2, larger).
    // Invariant: [1..lt] < p1, [lt..k] in [p1, p2), (gt..last) >= p2, [k..=gt] unknown.
    let (mut lt, mut k, mut gt) = (1, 1, last - 1);
    while k <= gt {
        if compare(&data[k], &data[0]) == Ordering::Less {
            data.swap(k, lt);
            lt += 1;
            k += 1;
        } else if compare(&data[k], &data[last]) != Ordering::Less {
            while k < gt && compare(&data[gt], &data[last]) == Ordering::Greater {
                gt -= 1;
            }
            data.swap(k, gt);
            gt -= 1;
            if compare(&data[k], &data[0]) == Ordering::Less {
                data.swap(k, lt);
                lt += 1;
            }
            k += 1;
        } else {
            k += 1;
        }
    }
    // Put both pivots in their final slots.
    data.swap(0, lt - 1);
    data.swap(last, gt + 1);

    let (head, tail) = data.split_at_mut(gt + 1);
    let (less, mid_part) = head.split_at_mut(lt - 1);
    let middle = &mut mid_part[1..];
    let greater = &mut tail[1..];
    dual_pivot_rec(less, compare);
    dual_pivot_rec(middle, compare);
    dual_pivot_rec(greater, compare);
}
