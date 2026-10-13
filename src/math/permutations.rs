//! All permutations of a slice.

/// Returns every permutation of `items`, each as a new `Vec`.
///
/// Uses Heap's algorithm: each new arrangement differs from the previous one by
/// a single swap, so the order is not lexicographic.
pub fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    let n = items.len();
    let mut current = items.to_vec();
    let mut out = vec![current.clone()];
    let mut counters = vec![0usize; n];
    let mut i = 0;
    while i < n {
        if counters[i] < i {
            if i % 2 == 0 {
                current.swap(0, i);
            } else {
                current.swap(counters[i], i);
            }
            out.push(current.clone());
            counters[i] += 1;
            i = 0;
        } else {
            counters[i] = 0;
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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
