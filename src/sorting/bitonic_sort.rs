//! Bitonic sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order with a bitonic sorting network.
pub fn bitonic_sort<T: Ord + Clone>(data: &mut [T]) {
    bitonic_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bitonic sort.
pub fn bitonic_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let size = n.next_power_of_two();
    // Pad with `None`, which compares greater than every real value, so the padding ends up at the back.
    let mut buf: Vec<Option<T>> = data.iter().cloned().map(Some).collect();
    buf.resize(size, None);

    let mut k = 2;
    while k <= size {
        let mut j = k / 2;
        while j > 0 {
            for i in 0..size {
                let partner = i ^ j;
                if partner > i {
                    // Blocks whose index has bit k clear sort ascending, the others descending.
                    let ascending = i & k == 0;
                    let ordering = compare_padded(&buf[i], &buf[partner], &mut compare);
                    let out_of_order = if ascending {
                        ordering == Ordering::Greater
                    } else {
                        ordering == Ordering::Less
                    };
                    if out_of_order {
                        buf.swap(i, partner);
                    }
                }
            }
            j /= 2;
        }
        k *= 2;
    }

    let sorted: Vec<T> = buf.into_iter().flatten().collect();
    data.clone_from_slice(&sorted);
}

/// Compares two possibly-padded values, treating `None` as larger than any value.
fn compare_padded<T, F>(a: &Option<T>, b: &Option<T>, compare: &mut F) -> Ordering
where
    F: FnMut(&T, &T) -> Ordering,
{
    match (a, b) {
        (Some(x), Some(y)) => compare(x, y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}
