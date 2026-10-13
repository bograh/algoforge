//! Subset enumeration.

/// Largest input accepted, which bounds the output to about a million subsets.
const MAX_ITEMS: usize = 20;

/// Returns every subset of `items`, or `None` for more than 20 items.
pub fn subsets<T: Clone>(items: &[T]) -> Option<Vec<Vec<T>>> {
    if items.len() > MAX_ITEMS {
        return None;
    }
    // Bit i of the mask decides whether items[i] is in the subset.
    let result = (0..1usize << items.len())
        .map(|mask| {
            items
                .iter()
                .enumerate()
                .filter(|(i, _)| ((mask >> i) & 1) == 1)
                .map(|(_, x)| x.clone())
                .collect()
        })
        .collect();
    Some(result)
}

/// Yields every submask of `mask`, including `0` and `mask` itself, in decreasing
/// order. There are `2^popcount(mask)` of them.
pub fn submasks(mask: u64) -> impl Iterator<Item = u64> {
    std::iter::successors(
        Some(mask),
        move |&s| if s == 0 { None } else { Some((s - 1) & mask) },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_items_give_eight_subsets() {
        let s = subsets(&[1, 2, 3]).expect("small input");
        assert_eq!(s.len(), 8);
        assert!(s.contains(&vec![]));
        assert!(s.contains(&vec![1, 3]));
        assert!(s.contains(&vec![1, 2, 3]));
    }

    #[test]
    fn empty_input_has_only_the_empty_subset() {
        let empty: [i32; 0] = [];
        assert_eq!(subsets(&empty), Some(vec![vec![]]));
    }

    #[test]
    fn subset_sizes_are_binomial() {
        let s = subsets(&['a', 'b', 'c', 'd']).expect("small input");
        let count_of_size = |k: usize| s.iter().filter(|x| x.len() == k).count();
        assert_eq!([0, 1, 2, 3, 4].map(count_of_size), [1, 4, 6, 4, 1]);
    }

    #[test]
    fn too_many_items_are_refused() {
        let big = vec![0u8; 21];
        assert_eq!(subsets(&big), None);
    }
    #[test]
    fn submasks_of_a_two_bit_mask() {
        let got: Vec<u64> = submasks(0b1010).collect();
        assert_eq!(got, [0b1010, 0b1000, 0b0010, 0b0000]);
    }

    #[test]
    fn submask_count_is_power_of_two() {
        for mask in [0u64, 1, 0b1101, 0xFF] {
            assert_eq!(submasks(mask).count() as u32, 1 << mask.count_ones());
        }
    }
}
