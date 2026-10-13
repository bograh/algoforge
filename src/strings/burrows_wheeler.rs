//! Burrows-Wheeler transform over bytes.

/// Returns the last column of the sorted rotations of `input`, together with
/// the row index of the original text among those rotations.
pub fn bwt_encode(_input: &[u8]) -> (Vec<u8>, usize) {
    todo!()
}

/// Inverts [`bwt_encode`]. Returns `None` if `primary` is not a valid row index.
pub fn bwt_decode(_last: &[u8], _primary: usize) -> Option<Vec<u8>> {
    todo!()
}
