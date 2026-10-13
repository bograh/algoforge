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
