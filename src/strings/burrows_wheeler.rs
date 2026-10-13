//! Burrows-Wheeler transform over bytes.

/// Returns the last column of the sorted rotations of `input`, together with
/// the row index of the original text among those rotations.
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

fn sorted_rotations(input: &[u8]) -> Vec<usize> {
    let n = input.len();
    let mut rotations: Vec<usize> = (0..n).collect();
    rotations.sort_by(|&a, &b| {
        (0..n)
            .map(|k| input[(a + k) % n])
            .cmp((0..n).map(|k| input[(b + k) % n]))
    });
    rotations
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
