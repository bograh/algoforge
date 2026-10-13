//! Stooge sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by recursively sorting overlapping two-thirds.
pub fn stooge_sort<T: Ord>(data: &mut [T]) {
    stooge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using stooge sort.
pub fn stooge_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    stooge_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn stooge_rec<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    if compare(&data[0], &data[n - 1]) == Ordering::Greater {
        data.swap(0, n - 1);
    }
    if n > 2 {
        let third = n / 3;
        let keep = n - third; // ceil(2n / 3)
        stooge_rec(&mut data[..keep], compare);
        stooge_rec(&mut data[third..], compare);
        stooge_rec(&mut data[..keep], compare);
    }
}
