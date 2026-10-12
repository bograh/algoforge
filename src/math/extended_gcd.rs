//! Extended Euclidean algorithm.
//!
//! Besides the gcd, the extended algorithm tracks Bezout coefficients `x` and
//! `y` such that `a * x + b * y = gcd(a, b)`. It runs the ordinary Euclidean
//! division steps and applies the same quotients to two extra columns of
//! coefficients. The coefficients are bounded by the inputs in magnitude, so
//! they are returned as `i128` and cannot overflow for `u64` inputs.
//!
//! [`solve_linear_diophantine`] builds on the same identity: it scales the
//! Bezout pair by `c / gcd(a, b)` when that quotient is an integer.
//!
//! - Time: O(log min(a, b))
//! - Space: O(1)

/// Returns `(g, x, y)` with `g = gcd(a, b)` and `a * x + b * y == g`.
///
/// # Examples
///
/// ```
/// use algoforge::math::extended_gcd::extended_gcd;
///
/// let (g, x, y) = extended_gcd(240, 46);
/// assert_eq!((g, x, y), (2, -9, 47));
/// assert_eq!(240 * x + 46 * y, 2);
/// ```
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

/// Solves `a * x + b * y == c` over the integers.
///
/// Returns one particular solution `(x, y)`, or `None` when no integer solution
/// exists. When `a == b == 0`, only `c == 0` is solvable.
///
/// # Examples
///
/// ```
/// use algoforge::math::extended_gcd::solve_linear_diophantine;
///
/// let (x, y) = solve_linear_diophantine(6, 9, 12).unwrap();
/// assert_eq!(6 * x + 9 * y, 12);
/// assert_eq!(solve_linear_diophantine(6, 9, 4), None);
/// ```
pub fn solve_linear_diophantine(a: u64, b: u64, c: u64) -> Option<(i128, i128)> {
    let (g, x, y) = extended_gcd(a, b);
    if g == 0 {
        return (c == 0).then_some((0, 0));
    }
    if c % g != 0 {
        return None;
    }
    let k = i128::from(c / g);
    Some((x.checked_mul(k)?, y.checked_mul(k)?))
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

    #[test]
    fn diophantine_solutions_satisfy_equation() {
        for (a, b, c) in [(6, 9, 3), (6, 9, 12), (240, 46, 10)] {
            let (x, y) = solve_linear_diophantine(a, b, c).unwrap();
            assert_eq!(i128::from(a) * x + i128::from(b) * y, i128::from(c));
        }
    }

    #[test]
    fn diophantine_without_solution() {
        assert_eq!(solve_linear_diophantine(6, 9, 4), None);
        assert_eq!(solve_linear_diophantine(0, 0, 3), None);
        assert_eq!(solve_linear_diophantine(0, 0, 0), Some((0, 0)));
    }
}
