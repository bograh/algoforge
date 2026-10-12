//! 0/1 knapsack.

/// Returns the maximum total value of items whose total weight fits in `capacity`.
///
/// Each item is `(weight, value)` and may be taken at most once.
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
