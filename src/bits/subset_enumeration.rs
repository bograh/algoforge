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
}
