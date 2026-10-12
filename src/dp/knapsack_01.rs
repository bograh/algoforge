//! 0/1 knapsack.
//!
//! Given items with a weight and a value, choose a subset whose total weight
//! does not exceed the capacity and whose total value is as large as possible.
//! Each item can be taken at most once.
//!
//! The standard recurrence is `best[i][w] = max(best[i-1][w], best[i-1][w - wi] + vi)`.
//! [`knapsack_01`] keeps only one row and walks the capacity backwards so every
//! item is counted once. [`knapsack_01_selection`] keeps the whole table so the
//! chosen items can be read back by walking it from the last row.
//!
//! - Time: O(n * W) for `n` items and capacity `W`
//! - Space: O(W) for [`knapsack_01`], O(n * W) for [`knapsack_01_selection`]

/// Returns the maximum total value of items whose total weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be taken at most once. Items heavier
/// than `capacity` are ignored.
///
/// # Examples
///
/// ```
/// use algoforge::dp::knapsack_01::knapsack_01;
///
/// let items = [(1, 1), (3, 4), (4, 5), (5, 7)];
/// assert_eq!(knapsack_01(&items, 7), 9);
/// ```
pub fn knapsack_01(items: &[(usize, u64)], capacity: usize) -> u64 {
    // best[w] = best value found so far with total weight at most w.
    let mut best = vec![0u64; capacity + 1];
    for &(weight, value) in items {
        if weight > capacity {
            continue;
        }
        // Walk backwards so each item is counted at most once per row.
        for w in (weight..=capacity).rev() {
            best[w] = best[w].max(best[w - weight].saturating_add(value));
        }
    }
    best[capacity]
}

/// Like [`knapsack_01`], but also returns the indices of the chosen items in ascending order.
///
/// # Examples
///
/// ```
/// use algoforge::dp::knapsack_01::knapsack_01_selection;
///
/// let items = [(1, 1), (3, 4), (4, 5), (5, 7)];
/// let (value, chosen) = knapsack_01_selection(&items, 7);
/// assert_eq!(value, 9);
/// assert_eq!(chosen, [1, 2]);
/// ```
pub fn knapsack_01_selection(items: &[(usize, u64)], capacity: usize) -> (u64, Vec<usize>) {
    let n = items.len();
    // table[i][w] = best value using only the first i items with capacity w.
    let mut table = vec![vec![0u64; capacity + 1]; n + 1];
    for (i, &(weight, value)) in items.iter().enumerate() {
        for w in 0..=capacity {
            let skip = table[i][w];
            table[i + 1][w] = if weight <= w {
                skip.max(table[i][w - weight].saturating_add(value))
            } else {
                skip
            };
        }
    }

    // Item i was taken exactly when including it changed the optimum.
    let mut chosen = Vec::new();
    let mut w = capacity;
    for i in (0..n).rev() {
        if table[i + 1][w] != table[i][w] {
            chosen.push(i);
            w -= items[i].0;
        }
    }
    chosen.reverse();
    (table[n][capacity], chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ITEMS: [(usize, u64); 4] = [(1, 1), (3, 4), (4, 5), (5, 7)];

    #[test]
    fn empty_items_have_no_value() {
        assert_eq!(knapsack_01(&[], 10), 0);
    }

    #[test]
    fn zero_capacity_takes_nothing() {
        assert_eq!(knapsack_01(&ITEMS, 0), 0);
    }

    #[test]
    fn oversized_items_are_skipped() {
        assert_eq!(knapsack_01(&[(10, 100), (2, 3)], 5), 3);
    }

    #[test]
    fn finds_known_optimum() {
        // Taking the items with weights 3 and 4 gives value 9.
        assert_eq!(knapsack_01(&ITEMS, 7), 9);
        assert_eq!(knapsack_01(&ITEMS, 12), 16);
    }

    #[test]
    fn each_item_used_at_most_once() {
        assert_eq!(knapsack_01(&[(2, 10)], 6), 10);
    }

    #[test]
    fn selection_matches_optimum_and_items() {
        let (value, chosen) = knapsack_01_selection(&ITEMS, 7);
        assert_eq!(value, 9);
        assert_eq!(chosen, [1, 2]);

        let total_weight: usize = chosen.iter().map(|&i| ITEMS[i].0).sum();
        assert!(total_weight <= 7);
    }
}
