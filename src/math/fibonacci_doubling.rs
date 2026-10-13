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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_values() {
        let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
        for (n, &f) in expected.iter().enumerate() {
            assert_eq!(fibonacci(n as u64), f, "F({n})");
        }
    }

    #[test]
    fn known_value() {
        assert_eq!(fibonacci(50), 12_586_269_025);
    }

    #[test]
    fn satisfies_recurrence() {
        for n in 2..=90 {
            assert_eq!(fibonacci(n), fibonacci(n - 1) + fibonacci(n - 2), "n = {n}");
        }
    }

    #[test]
    fn doubling_identity_holds() {
        for k in 1..=45 {
            let f = fibonacci(k);
            let f1 = fibonacci(k + 1);
            assert_eq!(fibonacci(2 * k), f * (2 * f1 - f));
        }
    }
}
