//! Cocktail shaker sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by alternating forward and backward bubble passes.
pub fn cocktail_shaker_sort<T: Ord>(data: &mut [T]) {
    cocktail_shaker_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using cocktail shaker sort.
pub fn cocktail_shaker_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    loop {
        let mut swapped = false;
        for i in 0..n - 1 {
            if compare(&data[i], &data[i + 1]) == Ordering::Greater {
                data.swap(i, i + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
        swapped = false;
        for i in (0..n - 1).rev() {
            if compare(&data[i], &data[i + 1]) == Ordering::Greater {
                data.swap(i, i + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }
}
