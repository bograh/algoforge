//! Unbounded knapsack.
//!
//! Like the 0/1 knapsack, but every item may be used any number of times. The
//! recurrence is `best[w] = max over items i of best[w - wi] + vi`, with `best`
//! starting at zero. Because `best[w - wi]` is read after earlier items have
//! already updated it, a single forward sweep over the capacity lets an item be
//! reused as often as it fits.
//!
//! Items with zero weight are ignored: they would add unbounded value at no cost.
//!
//! - Time: O(n * W) for `n` items and capacity `W`
//! - Space: O(W), plus O(W) extra for [`unbounded_knapsack_counts`]

/// Returns the maximum total value of any multiset of items whose weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be used any number of times. Items
/// with zero weight are ignored.
///
/// # Examples
///
/// ```
/// use algoforge::dp::unbounded_knapsack::unbounded_knapsack;
///
/// // Two copies of the weight-5 item fill capacity 12 for value 20.
/// assert_eq!(unbounded_knapsack(&[(5, 10)], 12), 20);
/// ```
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
///
/// # Examples
///
/// ```
/// use algoforge::dp::unbounded_knapsack::unbounded_knapsack_counts;
///
/// let items = [(2, 3), (3, 4)];
/// let (value, counts) = unbounded_knapsack_counts(&items, 7);
/// assert_eq!(value, 10);
/// assert_eq!(counts, [2, 1]);
/// ```
pub fn unbounded_knapsack_counts(items: &[(usize, u64)], capacity: usize) -> (u64, Vec<usize>) {
    let mut best = vec![0u64; capacity + 1];
    // last[w] = index of the item whose copy completed the best value for weight w.
    let mut last: Vec<Option<usize>> = vec![None; capacity + 1];
    for w in 1..=capacity {
        for (i, &(weight, value)) in items.iter().enumerate() {
            if weight == 0 || weight > w {
                continue;
            }
            let candidate = best[w - weight].saturating_add(value);
            if candidate > best[w] {
                best[w] = candidate;
                last[w] = Some(i);
            }
        }
    }

    // Walk back from the full capacity, peeling off one copy at a time.
    let mut counts = vec![0; items.len()];
    let mut w = capacity;
    while let Some(i) = last[w] {
        counts[i] += 1;
        w -= items[i].0;
    }
    (best[capacity], counts)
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

    #[test]
    fn counts_match_value_and_weight() {
        let items = [(2, 3), (3, 4)];
        let (value, counts) = unbounded_knapsack_counts(&items, 7);
        assert_eq!(value, 10);
        assert_eq!(counts, [2, 1]);

        let weight: usize = counts.iter().zip(&items).map(|(&c, &(w, _))| c * w).sum();
        assert!(weight <= 7);
    }
}
