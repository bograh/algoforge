//! Binary search on the answer.

/// Returns the smallest `x` in `lo..=hi` for which `pred` is true. `pred` must be
/// false for a prefix of the range and true afterwards.
pub fn min_satisfying<F>(_lo: u64, _hi: u64, _pred: F) -> Option<u64>
where
    F: FnMut(u64) -> bool,
{
    todo!()
}
