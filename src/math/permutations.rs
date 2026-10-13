//! All permutations of a slice.

/// Fills `out` with every arrangement of the items not yet marked in `used`.
fn extend<T: Clone>(items: &[T], used: &mut [bool], current: &mut Vec<T>, out: &mut Vec<Vec<T>>) {
    if current.len() == items.len() {
        out.push(current.clone());
        return;
    }
    for (i, item) in items.iter().enumerate() {
        if used[i] {
            continue;
        }
        used[i] = true;
        current.push(item.clone());
        extend(items, used, current, out);
        current.pop();
        used[i] = false;
    }
}

/// Returns every permutation of `items`, each as a new `Vec`.
///
/// Results come out in lexicographic order of input positions: for `[1, 2, 3]`
/// the first result is `[1, 2, 3]` and the last is `[3, 2, 1]`. Duplicate
/// values are treated as distinct positions, so they repeat in the output.
pub fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    let mut out = Vec::new();
    let mut used = vec![false; items.len()];
    let mut current = Vec::with_capacity(items.len());
    extend(items, &mut used, &mut current, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexicographic_order_by_position() {
        assert_eq!(
            permutations(&[1, 2, 3]),
            [
                vec![1, 2, 3],
                vec![1, 3, 2],
                vec![2, 1, 3],
                vec![2, 3, 1],
                vec![3, 1, 2],
                vec![3, 2, 1],
            ]
        );
    }

    #[test]
    fn duplicate_values_repeat() {
        assert_eq!(permutations(&['x', 'x']), [vec!['x', 'x'], vec!['x', 'x']]);
    }

    #[test]
    fn empty_input_has_one_empty_permutation() {
        let empty: Vec<i32> = Vec::new();
        assert_eq!(permutations(&empty), vec![Vec::<i32>::new()]);
    }

    #[test]
    fn counts_are_factorials() {
        let factorials = [1, 1, 2, 6, 24, 120];
        for (n, &f) in factorials.iter().enumerate() {
            let items: Vec<usize> = (0..n).collect();
            assert_eq!(permutations(&items).len(), f, "{n}!");
        }
    }

    #[test]
    fn every_result_is_distinct_and_complete() {
        let mut perms = permutations(&[1, 2, 3, 4]);
        perms.sort();
        perms.dedup();
        assert_eq!(perms.len(), 24);
        for p in &perms {
            let mut sorted = p.clone();
            sorted.sort();
            assert_eq!(sorted, [1, 2, 3, 4]);
        }
    }

    #[test]
    fn works_with_non_copy_items() {
        let perms = permutations(&["a".to_string(), "b".to_string()]);
        assert_eq!(perms.len(), 2);
        assert!(perms.contains(&vec!["b".to_string(), "a".to_string()]));
    }
}
