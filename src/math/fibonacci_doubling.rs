//! Fibonacci numbers by fast doubling.

/// Returns the `n`-th Fibonacci number, with `F(0) = 0` and `F(1) = 1`.
///
/// Valid for `n <= 90`, where every intermediate value fits in `u64`.
pub fn fibonacci(n: u64) -> u64 {
    // Invariant: (a, b) = (F(k), F(k+1)) for the prefix k of n's bits read so far.
    let (mut a, mut b) = (0u64, 1u64);
    for bit in (0..64).rev() {
        let doubled = a * (2 * b - a); // F(2k)
        let next = a * a + b * b; // F(2k+1)
        if (n >> bit) & 1 == 1 {
            a = next;
            b = doubled + next;
        } else {
            a = doubled;
            b = next;
        }
    }
    a
}
