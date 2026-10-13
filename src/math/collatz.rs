//! Collatz sequence.

/// Returns the number of steps for `n` to reach 1 under the Collatz map, or `None` for `0`.
///
/// The map sends an even `n` to `n / 2` and an odd `n` to `3n + 1`.
pub fn collatz_steps(mut n: u64) -> Option<u32> {
    if n == 0 {
        return None;
    }
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    Some(steps)
}
