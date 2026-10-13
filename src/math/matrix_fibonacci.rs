//! Fibonacci numbers by matrix exponentiation.
//!
//! The Fibonacci recurrence is linear, so it is a matrix power:
//!
//! ```text
//! [F(n+1) F(n)  ]   [1 1]^n
//! [F(n)   F(n-1)] = [1 0]
//! ```
//!
//! Repeated squaring computes the power in O(log n) matrix products. The
//! matrices are `2 x 2`, so each product costs a constant number of
//! multiplications. Entries are kept in `u128` and checked, so the function
//! reports overflow as `None` instead of panicking.
//!
//! - Time: O(log n) matrix multiplications
//! - Space: O(1)

type Matrix = [[u128; 2]; 2];

/// Multiplies two matrices, returning `None` if any entry overflows `u128`.
fn mat_mul(a: &Matrix, b: &Matrix) -> Option<Matrix> {
    let entry = |i: usize, j: usize| {
        a[i][0]
            .checked_mul(b[0][j])?
            .checked_add(a[i][1].checked_mul(b[1][j])?)
    };
    Some([[entry(0, 0)?, entry(0, 1)?], [entry(1, 0)?, entry(1, 1)?]])
}

/// Returns the `n`-th Fibonacci number, with `F(0) = 0` and `F(1) = 1`.
///
/// Returns `None` when `F(n)` does not fit in a `u64`, i.e. for `n > 93`.
///
/// # Examples
///
/// ```
/// use algoforge::math::matrix_fibonacci::fibonacci;
///
/// assert_eq!(fibonacci(10), Some(55));
/// assert_eq!(fibonacci(93), Some(12_200_160_415_121_876_738));
/// assert_eq!(fibonacci(94), None);
/// ```
pub fn fibonacci(n: u64) -> Option<u64> {
    let mut result: Matrix = [[1, 0], [0, 1]];
    let mut base: Matrix = [[1, 1], [1, 0]];
    let mut e = n;
    // Intermediate entries are at most F(n + 1), so u128 covers every input whose result fits in u64.
    while e > 0 {
        if e & 1 == 1 {
            result = mat_mul(&result, &base)?;
        }
        e >>= 1;
        if e > 0 {
            base = mat_mul(&base, &base)?;
        }
    }
    u64::try_from(result[0][1]).ok()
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
    fn matches_iterative_recurrence() {
        let (mut a, mut b) = (0u64, 1u64);
        for n in 0..=90 {
            assert_eq!(fibonacci(n), Some(a), "F({n})");
            (a, b) = (b, a + b);
        }
    }

    #[test]
    fn largest_value_that_fits_in_u64() {
        assert_eq!(fibonacci(93), Some(12_200_160_415_121_876_738));
    }

    #[test]
    fn overflowing_values_return_none() {
        assert_eq!(fibonacci(94), None);
        assert_eq!(fibonacci(u64::MAX), None);
    }

    #[test]
    fn known_large_value() {
        assert_eq!(fibonacci(50), Some(12_586_269_025));
    }

    #[test]
    fn satisfies_recurrence() {
        for n in 2..=80 {
            assert_eq!(
                fibonacci(n),
                Some(fibonacci(n - 1).unwrap() + fibonacci(n - 2).unwrap())
            );
        }
    }
}
