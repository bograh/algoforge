//! Longest increasing subsequence.

/// Returns the length of the longest strictly increasing subsequence of `items`.
pub fn lis_length<T: Ord + Clone>(items: &[T]) -> usize {
    longest_increasing_subsequence(items).len()
}

/// Returns one longest strictly increasing subsequence of `items`.
pub fn longest_increasing_subsequence<T: Ord + Clone>(items: &[T]) -> Vec<T> {
    let n = items.len();
    // run[i] = length of the longest increasing subsequence ending at index i.
    let mut run = vec![1usize; n];
    let mut prev: Vec<Option<usize>> = vec![None; n];
    for i in 0..n {
        for j in 0..i {
            if items[j] < items[i] && run[j] + 1 > run[i] {
                run[i] = run[j] + 1;
                prev[i] = Some(j);
            }
        }
    }

    let Some(mut cur) = (0..n).max_by_key(|&i| run[i]) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(run[cur]);
    loop {
        out.push(items[cur].clone());
        match prev[cur] {
            Some(p) => cur = p,
            None => break,
        }
    }
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_strictly_increasing<T: Ord>(v: &[T]) -> bool {
        v.windows(2).all(|w| w[0] < w[1])
    }

    #[test]
    fn empty_input_gives_empty_result() {
        let empty: [i32; 0] = [];
        assert_eq!(lis_length(&empty), 0);
        assert!(longest_increasing_subsequence(&empty).is_empty());
    }

    #[test]
    fn sorted_input_is_its_own_lis() {
        let v = [1, 2, 3, 4, 5];
        assert_eq!(longest_increasing_subsequence(&v), v);
    }

    #[test]
    fn decreasing_input_has_length_one() {
        let v = [5, 4, 3, 2, 1];
        assert_eq!(lis_length(&v), 1);
    }

    #[test]
    fn duplicates_do_not_extend_a_run() {
        let v = [2, 2, 2, 3];
        let lis = longest_increasing_subsequence(&v);
        assert_eq!(lis.len(), 2);
        assert!(is_strictly_increasing(&lis));
    }

    #[test]
    fn known_example_has_length_four() {
        let v = [10, 9, 2, 5, 3, 7, 101, 18];
        let lis = longest_increasing_subsequence(&v);
        assert_eq!(lis.len(), 4);
        assert!(is_strictly_increasing(&lis));
    }
}
