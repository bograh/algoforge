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
