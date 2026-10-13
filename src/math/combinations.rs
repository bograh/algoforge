//! All k-element combinations of a slice.

fn collect<T: Clone>(
    items: &[T],
    k: usize,
    start: usize,
    current: &mut Vec<T>,
    out: &mut Vec<Vec<T>>,
) {
    let needed = k - current.len();
    if needed == 0 {
        out.push(current.clone());
        return;
    }
    for (i, item) in items.iter().enumerate().skip(start) {
        // Too few items remain from here on to fill the slots still needed.
        if items.len() - i < needed {
            break;
        }
        current.push(item.clone());
        collect(items, k, i + 1, current, out);
        current.pop();
    }
}

/// Returns every `k`-element subset of `items`, preserving input order within each subset.
///
/// Results are in lexicographic order of positions. `k == 0` yields one empty
/// combination, and `k > items.len()` yields none.
pub fn combinations<T: Clone>(items: &[T], k: usize) -> Vec<Vec<T>> {
    if k > items.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut current = Vec::with_capacity(k);
    collect(items, k, 0, &mut current, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binomial_table(n: usize) -> Vec<Vec<usize>> {
        let mut t = vec![vec![0usize; n + 1]; n + 1];
        for row in 0..=n {
            t[row][0] = 1;
            for col in 1..=row {
                t[row][col] = t[row - 1][col - 1] + if col < row { t[row - 1][col] } else { 0 };
            }
        }
        t
    }

    #[test]
    fn two_of_four_in_order() {
        assert_eq!(
            combinations(&[1, 2, 3, 4], 2),
            [
                vec![1, 2],
                vec![1, 3],
                vec![1, 4],
                vec![2, 3],
                vec![2, 4],
                vec![3, 4],
            ]
        );
    }

    #[test]
    fn edge_values_of_k() {
        assert_eq!(combinations(&[1, 2, 3], 0), [Vec::<i32>::new()]);
        assert!(combinations(&[1, 2, 3], 4).is_empty());
        assert_eq!(combinations(&[1, 2, 3], 3), [vec![1, 2, 3]]);
    }

    #[test]
    fn counts_match_binomial_table() {
        let table = binomial_table(7);
        let items: Vec<usize> = (0..7).collect();
        for (n, row) in table.iter().enumerate() {
            for (k, &expected) in row.iter().enumerate().take(n + 1) {
                assert_eq!(combinations(&items[..n], k).len(), expected, "C({n},{k})");
            }
        }
    }

    #[test]
    fn large_search_is_complete() {
        let items: Vec<u32> = (0..10).collect();
        let all = combinations(&items, 5);
        assert_eq!(all.len(), 252);
        assert_eq!(all.first(), Some(&vec![0, 1, 2, 3, 4]));
        assert_eq!(all.last(), Some(&vec![5, 6, 7, 8, 9]));
    }

    #[test]
    fn every_combination_has_length_k() {
        for combo in combinations(&['a', 'b', 'c', 'd', 'e'], 3) {
            assert_eq!(combo.len(), 3);
        }
    }
}
