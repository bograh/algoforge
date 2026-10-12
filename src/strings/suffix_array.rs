//! Suffix array construction by prefix doubling.

/// Returns the starting indices of all suffixes of `s`, sorted lexicographically.
/// For `"banana"` the result is `[5, 3, 1, 0, 4, 2]`. Empty input gives an empty vector.
pub fn suffix_array(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    let mut sa: Vec<usize> = (0..n).collect();
    let mut rank: Vec<usize> = s.iter().map(|&b| usize::from(b)).collect();
    let mut next_rank = vec![0; n];
    let mut k = 1;
    while k < n {
        // Sort by the first 2k characters: (rank of i, rank of i + k), where a
        // missing second half sorts before everything else.
        let key = |i: usize| (rank[i], rank.get(i + k).map_or(0, |&r| r + 1));
        sa.sort_by_key(|&i| key(i));

        next_rank[sa[0]] = 0;
        for w in 1..n {
            let bump = usize::from(key(sa[w - 1]) != key(sa[w]));
            next_rank[sa[w]] = next_rank[sa[w - 1]] + bump;
        }
        std::mem::swap(&mut rank, &mut next_rank);
        if rank[sa[n - 1]] == n - 1 {
            break;
        }
        k *= 2;
    }
    sa
}
