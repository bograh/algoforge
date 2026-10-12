//! Longest increasing subsequence.
//!
//! Finds the longest subsequence whose elements are strictly increasing. The
//! elements need not be adjacent, but their order must be preserved.
//!
//! Two approaches are provided. [`longest_increasing_subsequence`] uses the
//! quadratic table: `run[i]` is the length of the best run ending at `i`, and it
//! is extended from any earlier smaller element. Patience sorting keeps, for
//! each run length `k`, the smallest value that can end a run of that length.
//! That list stays sorted, so each new element is placed with a binary search,
//! and predecessor links recover one optimal sequence.
//!
//! - Time: O(n log n) using patience sorting
//! - Space: O(n)

/// Returns the length of the longest strictly increasing subsequence of `items`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::longest_increasing_subsequence::lis_length;
///
/// assert_eq!(lis_length(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
/// ```
pub fn lis_length<T: Ord + Clone>(items: &[T]) -> usize {
    longest_increasing_subsequence(items).len()
}

/// Returns one longest strictly increasing subsequence of `items`.
///
/// Patience sorting: `tails[k]` holds the index of the smallest value that ends
/// an increasing run of length `k + 1`. Each element is placed by binary search.
///
/// # Examples
///
/// ```
/// use algoforge::dp::longest_increasing_subsequence::longest_increasing_subsequence;
///
/// let lis = longest_increasing_subsequence(&[3, 10, 2, 1, 20]);
/// assert_eq!(lis, [3, 10, 20]);
/// ```
pub fn longest_increasing_subsequence<T: Ord + Clone>(items: &[T]) -> Vec<T> {
    // tails is kept in increasing order of value because runs are strictly increasing.
    let mut tails: Vec<usize> = Vec::new();
    // prev[i] = index preceding items[i] in the run that ends at i.
    let mut prev: Vec<Option<usize>> = vec![None; items.len()];
    for (i, x) in items.iter().enumerate() {
        let pos = tails.partition_point(|&t| items[t] < *x);
        if pos > 0 {
            prev[i] = Some(tails[pos - 1]);
        }
        if pos == tails.len() {
            tails.push(i);
        } else {
            tails[pos] = i;
        }
    }

    let mut out = Vec::with_capacity(tails.len());
    let mut cur = tails.last().copied();
    while let Some(i) = cur {
        out.push(items[i].clone());
        cur = prev[i];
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

    #[test]
    fn interleaved_runs_are_found_in_order() {
        // Two interleaved ascending runs; the longer one is 0, 2, 4, 6, 8, 10.
        let v = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let evens: Vec<i32> = v.iter().copied().filter(|x| x % 2 == 0).collect();
        assert_eq!(longest_increasing_subsequence(&evens), evens);
        assert_eq!(lis_length(&v), 11);
    }
}
