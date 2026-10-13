//! Chinese remainder theorem.
//!
//! Given congruences `x ≡ a_i (mod m_i)`, finds the unique `x` modulo the lcm
//! of the moduli. The solution is built one congruence at a time. Suppose `x`
//! already satisfies the first `k` congruences and `M` is the lcm of their
//! moduli. The next solution has the form `x + M * t`, and `t` is chosen so that
//! `M * t ≡ a - x (mod m)`. That is linear and solvable through a modular
//! inverse when `gcd(M, m) = 1`. For shared factors, the congruence is solvable
//! exactly when `gcd(M, m)` divides `a - x`.
//!
//! All products are formed in `u128`; the combined modulus is checked for
//! overflow of `u64`.
//!
//! - Time: O(k log max(m_i)) for `k` congruences
//! - Space: O(1)

/// Inverse of `a` modulo `m`, if `gcd(a, m) == 1`.
fn inv_mod(a: u64, m: u64) -> Option<u64> {
    let (mut old_r, mut r) = (i128::from(a % m), i128::from(m));
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    (old_r == 1).then(|| old_s.rem_euclid(i128::from(m)) as u64)
}

/// Greatest common divisor, used to detect shared factors between moduli.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Solves `x ≡ a (mod m)` for every `(a, m)` pair, returning `(x, M)` with `0 <= x < M`.
///
/// Moduli need not be coprime: each new congruence is checked against the
/// current solution modulo the gcd of the two moduli. `None` means the system is
/// inconsistent, a modulus is zero, or the combined modulus overflows `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::math::chinese_remainder::chinese_remainder;
///
/// // x ≡ 2 (mod 3), x ≡ 3 (mod 5), x ≡ 2 (mod 7)
/// assert_eq!(chinese_remainder(&[(2, 3), (3, 5), (2, 7)]), Some((23, 105)));
/// assert_eq!(chinese_remainder(&[(1, 4), (2, 6)]), None);
/// ```
pub fn chinese_remainder(congruences: &[(u64, u64)]) -> Option<(u64, u64)> {
    let (mut x, mut modulus) = (0u64, 1u64);
    for &(a, m) in congruences {
        if m == 0 {
            return None;
        }
        // We need x' = x + modulus * t with modulus * t ≡ a - x (mod m).
        let diff = (u128::from(a) + u128::from(m) - u128::from(x % m)) % u128::from(m);
        let g = gcd(modulus, m);
        if diff % u128::from(g) != 0 {
            return None;
        }
        // Dividing by g leaves a congruence with coprime modulus m / g.
        let reduced_m = m / g;
        let inv = inv_mod(modulus / g, reduced_m)?;
        let t = (diff / u128::from(g)) * u128::from(inv) % u128::from(reduced_m);
        x = (u128::from(x) + u128::from(modulus) * t) as u64;
        modulus = (modulus / g).checked_mul(m)?;
    }
    Some((x, modulus))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sun_zi_example() {
        assert_eq!(
            chinese_remainder(&[(2, 3), (3, 5), (2, 7)]),
            Some((23, 105))
        );
    }

    #[test]
    fn empty_system_has_every_residue() {
        assert_eq!(chinese_remainder(&[]), Some((0, 1)));
    }

    #[test]
    fn solution_satisfies_every_congruence() {
        let system = [(1, 4), (2, 9), (3, 25), (4, 49)];
        let (x, m) = chinese_remainder(&system).unwrap();
        assert_eq!(m, 4 * 9 * 25 * 49);
        for (a, modulus) in system {
            assert_eq!(x % modulus, a);
        }
    }

    #[test]
    fn consistent_non_coprime_moduli_are_solved() {
        // x ≡ 2 (mod 4) and x ≡ 4 (mod 6) share the solution x ≡ 10 (mod 12).
        assert_eq!(chinese_remainder(&[(2, 4), (4, 6)]), Some((10, 12)));
    }

    #[test]
    fn inconsistent_non_coprime_moduli_are_rejected() {
        // Parity conflict: x would have to be both odd and even.
        assert_eq!(chinese_remainder(&[(1, 4), (2, 6)]), None);
    }

    #[test]
    fn zero_modulus_is_rejected() {
        assert_eq!(chinese_remainder(&[(1, 0)]), None);
    }
}
