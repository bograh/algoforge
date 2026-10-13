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
