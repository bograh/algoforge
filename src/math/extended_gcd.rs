//! Extended Euclidean algorithm.

/// Returns `(g, x, y)` with `g = gcd(a, b)` and `a * x + b * y == g`.
pub fn extended_gcd(a: u64, b: u64) -> (u64, i128, i128) {
    let (mut old_r, mut r) = (i128::from(a), i128::from(b));
    let (mut old_s, mut s) = (1i128, 0i128);
    let (mut old_t, mut t) = (0i128, 1i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
        (old_t, t) = (t, old_t - q * t);
    }
    (old_r as u64, old_s, old_t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_bezout(a: u64, b: u64) {
        let (g, x, y) = extended_gcd(a, b);
        assert_eq!(i128::from(a) * x + i128::from(b) * y, i128::from(g));
        if g > 0 {
            assert_eq!(a % g, 0);
            assert_eq!(b % g, 0);
        }
    }

    #[test]
    fn classic_example() {
        assert_eq!(extended_gcd(240, 46), (2, -9, 47));
    }

    #[test]
    fn bezout_identity_holds() {
        for (a, b) in [(12, 18), (17, 5), (99, 1001), (1, 1), (7, 0)] {
            assert_bezout(a, b);
        }
    }

    #[test]
    fn zero_inputs() {
        assert_eq!(extended_gcd(0, 5), (5, 0, 1));
        assert_eq!(extended_gcd(0, 0), (0, 1, 0));
    }

    #[test]
    fn coprime_pair_has_unit_gcd() {
        let (g, _, _) = extended_gcd(35, 64);
        assert_eq!(g, 1);
        assert_bezout(35, 64);
    }
}
