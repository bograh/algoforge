//! Chinese remainder theorem.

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

/// Solves `x ≡ a (mod m)` for every `(a, m)` pair, returning `(x, M)` with `0 <= x < M`.
///
/// The moduli must be pairwise coprime; otherwise, or if the product overflows
/// `u64`, `None` is returned.
pub fn chinese_remainder(congruences: &[(u64, u64)]) -> Option<(u64, u64)> {
    let (mut x, mut modulus) = (0u64, 1u64);
    for &(a, m) in congruences {
        if m == 0 {
            return None;
        }
        // Writing x' = x + modulus * t, we need modulus * t ≡ a - x (mod m).
        let inv = inv_mod(modulus, m)?;
        let diff = (u128::from(a) + u128::from(m) - u128::from(x % m)) % u128::from(m);
        let t = diff * u128::from(inv) % u128::from(m);
        x = (u128::from(x) + u128::from(modulus) * t) as u64;
        modulus = modulus.checked_mul(m)?;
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
    fn non_coprime_moduli_are_rejected() {
        assert_eq!(chinese_remainder(&[(0, 4), (2, 6)]), None);
    }

    #[test]
    fn zero_modulus_is_rejected() {
        assert_eq!(chinese_remainder(&[(1, 0)]), None);
    }
}
