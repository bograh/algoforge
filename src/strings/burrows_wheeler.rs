//! Burrows-Wheeler transform over bytes.
//!
//! The transform writes out every cyclic rotation of the input in sorted
//! order and keeps the last byte of each row. Rotations that share a long
//! prefix sort next to each other, and their preceding bytes often match, so
//! the output tends to contain long runs of equal bytes. That makes it a good
//! front end for run-length or move-to-front coding, as in bzip2.
//!
//! No end-of-text marker is needed. The encoder returns the row where the
//! original text ended up, and the decoder needs that row to start walking
//! the LF mapping backwards.
//!
//! How it works:
//!
//! - Encode: sort the rotations by prefix doubling. Each round doubles the
//!   number of bytes the ranks describe, so the sort finishes in O(log n)
//!   rounds.
//! - Decode: build the first column with a counting sort, map each row to the
//!   row of the preceding character (the LF mapping), and follow that mapping
//!   from the primary row.
//!
//! - Time: O(n log^2 n) to encode, O(n + 256) to decode
//! - Space: O(n) for both directions

/// Returns the last column of the sorted rotations of `input`, together with
/// the row index of the original text among those rotations.
///
/// Empty input gives an empty column and index `0`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::burrows_wheeler::bwt_encode;
///
/// let (last, primary) = bwt_encode(b"banana");
/// assert_eq!(last, b"nnbaaa");
/// assert_eq!(primary, 3);
/// ```
pub fn bwt_encode(input: &[u8]) -> (Vec<u8>, usize) {
    let n = input.len();
    if n == 0 {
        return (Vec::new(), 0);
    }
    let rotations = sorted_rotations(input);
    let primary = rotations
        .iter()
        .position(|&r| r == 0)
        .expect("rotation 0 is always present");
    let last = rotations.iter().map(|&r| input[(r + n - 1) % n]).collect();
    (last, primary)
}

/// Inverts [`bwt_encode`]. Returns `None` if `primary` is not a valid row index.
///
/// # Examples
///
/// ```
/// use algoforge::strings::burrows_wheeler::{bwt_decode, bwt_encode};
///
/// let (last, primary) = bwt_encode(b"mississippi");
/// assert_eq!(bwt_decode(&last, primary).unwrap(), b"mississippi");
/// assert_eq!(bwt_decode(&last, last.len()), None);
/// ```
pub fn bwt_decode(last: &[u8], primary: usize) -> Option<Vec<u8>> {
    if last.is_empty() {
        return (primary == 0).then(Vec::new);
    }
    if primary >= last.len() {
        return None;
    }
    // Counting sort gives the first column; `lf` maps each row to the row
    // that holds the character preceding it in the original text.
    let mut starts = [0usize; 256];
    for &b in last {
        starts[b as usize] += 1;
    }
    let mut total = 0;
    for count in starts.iter_mut() {
        let c = *count;
        *count = total;
        total += c;
    }
    let mut seen = [0usize; 256];
    let lf: Vec<usize> = last
        .iter()
        .map(|&b| {
            let idx = starts[b as usize] + seen[b as usize];
            seen[b as usize] += 1;
            idx
        })
        .collect();

    let mut out = Vec::with_capacity(last.len());
    let mut row = primary;
    for _ in 0..last.len() {
        out.push(last[row]);
        row = lf[row];
    }
    out.reverse();
    Some(out)
}

/// Sorts all cyclic rotations of `input` by prefix doubling.
///
/// After round `k` the ranks describe the first `2k` bytes of each rotation,
/// so the loop stops once every rank is distinct or `k` covers the whole
/// input. Periodic inputs keep equal ranks for identical rotations, and the
/// `k >= n` bound stops the loop for them.
fn sorted_rotations(input: &[u8]) -> Vec<usize> {
    let n = input.len();
    let mut order: Vec<usize> = (0..n).collect();
    let mut rank: Vec<usize> = input.iter().map(|&b| usize::from(b)).collect();
    let mut next = vec![0usize; n];
    let mut k = 1;
    loop {
        let key = |i: usize| (rank[i], rank[(i + k) % n]);
        order.sort_unstable_by_key(|&i| key(i));
        next[order[0]] = 0;
        for w in 1..n {
            let bump = usize::from(key(order[w - 1]) != key(order[w]));
            next[order[w]] = next[order[w - 1]] + bump;
        }
        std::mem::swap(&mut rank, &mut next);
        if rank[order[n - 1]] == n - 1 || k >= n {
            return order;
        }
        k *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_encode(input: &[u8]) -> (Vec<u8>, usize) {
        let n = input.len();
        let mut rotations: Vec<usize> = (0..n).collect();
        rotations.sort_by(|&a, &b| {
            (0..n)
                .map(|k| input[(a + k) % n])
                .cmp((0..n).map(|k| input[(b + k) % n]))
        });
        let primary = rotations.iter().position(|&r| r == 0).unwrap();
        let last = rotations.iter().map(|&r| input[(r + n - 1) % n]).collect();
        (last, primary)
    }

    #[test]
    fn encodes_banana() {
        assert_eq!(bwt_encode(b"banana"), (b"nnbaaa".to_vec(), 3));
    }

    #[test]
    fn decodes_banana() {
        assert_eq!(bwt_decode(b"nnbaaa", 3), Some(b"banana".to_vec()));
    }

    #[test]
    fn round_trips_various_inputs() {
        for input in [&b"mississippi"[..], b"a", b"abracadabra", b"zyx"] {
            let (last, primary) = bwt_encode(input);
            assert_eq!(bwt_decode(&last, primary).as_deref(), Some(input));
        }
    }

    #[test]
    fn handles_empty_input() {
        assert_eq!(bwt_encode(b""), (Vec::new(), 0));
        assert_eq!(bwt_decode(&[], 0), Some(Vec::new()));
        assert_eq!(bwt_decode(&[], 1), None);
    }

    #[test]
    fn rejects_out_of_range_primary() {
        assert_eq!(bwt_decode(b"nnbaaa", 6), None);
    }

    #[test]
    fn output_is_a_permutation_of_input() {
        let input = b"mississippi";
        let (mut last, _) = bwt_encode(input);
        let mut sorted = input.to_vec();
        last.sort_unstable();
        sorted.sort_unstable();
        assert_eq!(last, sorted);
    }

    #[test]
    fn periodic_input_terminates_and_round_trips() {
        let input = b"abababab";
        let (last, primary) = bwt_encode(input);
        assert_eq!(bwt_decode(&last, primary).as_deref(), Some(&input[..]));
        assert_eq!(bwt_encode(&[7u8; 1000]).0, vec![7u8; 1000]);
    }

    #[test]
    fn matches_naive_sort_on_pseudo_random_input() {
        // Tiny fixed-seed LCG over a 3-letter alphabet to force many ties.
        let mut state: u32 = 12345;
        for len in 1..60 {
            let input: Vec<u8> = (0..len)
                .map(|_| {
                    state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    b'a' + ((state >> 16) % 3) as u8
                })
                .collect();
            assert_eq!(bwt_encode(&input), naive_encode(&input), "input {input:?}");
        }
    }
}
