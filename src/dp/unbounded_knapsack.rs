//! Unbounded knapsack.

/// Returns the maximum total value of any multiset of items whose weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be used any number of times.
pub fn unbounded_knapsack(items: &[(usize, u64)], capacity: usize) -> u64 {
    // best[w] = best value with total weight at most w.
    let mut best = vec![0u64; capacity + 1];
    for &(weight, value) in items {
        if weight == 0 {
            continue;
        }
        // Forward sweep: best[w - weight] may already include this item.
        for w in weight..=capacity {
            best[w] = best[w].max(best[w - weight].saturating_add(value));
        }
    }
    best[capacity]
}

/// Like [`unbounded_knapsack`], but also returns how many copies of each item are used.
pub fn unbounded_knapsack_counts(_items: &[(usize, u64)], _capacity: usize) -> (u64, Vec<usize>) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_items_have_no_value() {
        assert_eq!(unbounded_knapsack(&[], 10), 0);
    }

    #[test]
    fn unreachable_capacity_gives_zero() {
        assert_eq!(unbounded_knapsack(&[(4, 7)], 3), 0);
    }

    #[test]
    fn item_can_be_repeated() {
        // Two copies of the weight-5 item fill capacity 12 exactly as far as they go.
        assert_eq!(unbounded_knapsack(&[(5, 10)], 12), 20);
    }

    #[test]
    fn mixes_items_for_best_value() {
        // Two 2s and one 3 fill weight 7 for value 10.
        assert_eq!(unbounded_knapsack(&[(2, 3), (3, 4)], 7), 10);
    }

    #[test]
    fn zero_weight_items_are_ignored() {
        assert_eq!(unbounded_knapsack(&[(0, 100), (2, 3)], 4), 6);
    }
}
