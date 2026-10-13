//! Catalan numbers.

/// Returns the `n`-th Catalan number, with `C(0) = 1`.
pub fn catalan(n: u64) -> u64 {
    let mut c: u128 = 1;
    for k in 0..n {
        let k = u128::from(k);
        // C(k+1) = C(k) * 2(2k+1) / (k+2); the division is always exact.
        c = c * 2 * (2 * k + 1) / (k + 2);
    }
    c as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_values() {
        let expected = [1, 1, 2, 5, 14, 42, 132, 429, 1430, 4862];
        for (n, &c) in expected.iter().enumerate() {
            assert_eq!(catalan(n as u64), c, "C({n})");
        }
    }

    #[test]
    fn satisfies_convolution_recurrence() {
        for n in 0..15 {
            let sum: u64 = (0..=n).map(|i| catalan(i) * catalan(n - i)).sum();
            assert_eq!(catalan(n + 1), sum, "recurrence fails at {n}");
        }
    }

    #[test]
    fn twentieth_value() {
        assert_eq!(catalan(20), 6_564_120_420);
    }

    #[test]
    fn monotonically_increasing() {
        for n in 1..25 {
            assert!(catalan(n + 1) > catalan(n));
        }
    }
}
