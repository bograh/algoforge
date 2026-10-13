//! Fibonacci numbers by fast doubling.
//!
//! Uses the doubling identities for consecutive values `(a, b) = (F(k), F(k+1))`:
//!
//! - `F(2k) = F(k) * (2 F(k+1) - F(k))`
//! - `F(2k+1) = F(k)^2 + F(k+1)^2`
//!
//! The bits of `n` are read from the most significant end. Each bit doubles the
//! prefix `k`, and a set bit also advances it by one. Leading zero bits leave
//! `(F(0), F(1))` unchanged, so the loop needs no bit scan.
//!
//! - Time: O(log n) arithmetic operations
//! - Space: O(1)

/// Returns the `n`-th Fibonacci number, with `F(0) = 0` and `F(1) = 1`.
///
/// Returns `None` when `F(n)` does not fit in a `u64`, i.e. for `n > 93`.
///
/// # Examples
///
/// ```
/// use algoforge::math::fibonacci_doubling::fibonacci;
///
/// assert_eq!(fibonacci(10), Some(55));
/// assert_eq!(fibonacci(94), None);
/// ```
pub fn fibonacci(n: u64) -> Option<u64> {
    // Invariant: (a, b) = (F(k), F(k+1)) for the prefix k of n's bits read so far.
    // All arithmetic is checked, so an overflow of any intermediate reports None.
    let (mut a, mut b) = (0u128, 1u128);
    for bit in (0..64).rev() {
        let doubled = a.checked_mul(b.checked_mul(2)?.checked_sub(a)?)?; // F(2k)
        let next = a.checked_mul(a)?.checked_add(b.checked_mul(b)?)?; // F(2k+1)
        if (n >> bit) & 1 == 1 {
            a = next;
            b = doubled.checked_add(next)?;
        } else {
            a = doubled;
            b = next;
        }
    }
    u64::try_from(a).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_values() {
        let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
        for (n, &f) in expected.iter().enumerate() {
            assert_eq!(fibonacci(n as u64), Some(f), "F({n})");
        }
    }

    #[test]
    fn known_value() {
        assert_eq!(fibonacci(50), Some(12_586_269_025));
    }

    #[test]
    fn largest_value_that_fits_in_u64() {
        assert_eq!(fibonacci(93), Some(12_200_160_415_121_876_738));
        assert_eq!(fibonacci(94), None);
        assert_eq!(fibonacci(u64::MAX), None);
    }

    #[test]
    fn satisfies_recurrence() {
        for n in 2..=90 {
            let sum = fibonacci(n - 1).unwrap() + fibonacci(n - 2).unwrap();
            assert_eq!(fibonacci(n), Some(sum), "n = {n}");
        }
    }

    #[test]
    fn doubling_identity_holds() {
        for k in 1..=45 {
            let f = fibonacci(k).unwrap();
            let f1 = fibonacci(k + 1).unwrap();
            assert_eq!(fibonacci(2 * k), Some(f * (2 * f1 - f)));
        }
    }
}
