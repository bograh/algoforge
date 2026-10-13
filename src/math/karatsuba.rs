//! Karatsuba multiplication.
//!
//! Numbers are stored as little-endian base-2^32 limbs. Splitting each operand into
//! a low and high half, `a = a1 B^m + a0` and `b = b1 B^m + b0`, the product needs
//! only three half-size multiplications: `z0 = a0 b0`, `z2 = a1 b1` and
//! `z1 = (a0 + a1)(b0 + b1) - z0 - z2`. Combining them gives
//! `z2 B^2m + z1 B^m + z0`. Below a cutoff the quadratic schoolbook method is used.
//!
//! - Time: O(n^log2(3)), about O(n^1.585), for n limbs; schoolbook is O(n^2)
//! - Space: O(n) for the temporary sums

/// Below this many limbs the quadratic schoolbook method is faster.
const CUTOFF: usize = 32;

/// Multiplies two unsigned integers stored as little-endian base-2^32 limbs.
///
/// The result has no trailing zero limbs, so zero is an empty vector.
///
/// # Examples
///
/// ```
/// use algoforge::math::karatsuba::multiply;
///
/// assert_eq!(multiply(&[u32::MAX], &[2]), vec![u32::MAX - 1, 1]);
/// ```
pub fn multiply(a: &[u32], b: &[u32]) -> Vec<u32> {
    let a = trimmed(a);
    let b = trimmed(b);
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    if a.len().min(b.len()) < CUTOFF {
        return trimmed(&school(a, b)).to_vec();
    }
    let m = a.len().max(b.len()) / 2;
    let (a_lo, a_hi) = split(a, m);
    let (b_lo, b_hi) = split(b, m);
    let z0 = multiply(a_lo, b_lo);
    let z2 = multiply(a_hi, b_hi);
    let z1_full = multiply(&add(a_lo, a_hi), &add(b_lo, b_hi));
    // The cross term (a_lo + a_hi)(b_lo + b_hi) - z0 - z2 has no negative result.
    let z1 = sub(&sub(&z1_full, &z0), &z2);
    let partial = add(&shifted(&z2, 2 * m), &shifted(&z1, m));
    trimmed(&add(&partial, &z0)).to_vec()
}

/// Converts a limb vector to a `u128`, or `None` if the value does not fit.
///
/// # Examples
///
/// ```
/// use algoforge::math::karatsuba::to_u128;
///
/// assert_eq!(to_u128(&[1, 1]), Some((1u128 << 32) + 1));
/// ```
pub fn to_u128(limbs: &[u32]) -> Option<u128> {
    let limbs = trimmed(limbs);
    if limbs.len() > 4 {
        return None;
    }
    Some(
        limbs
            .iter()
            .rev()
            .fold(0, |acc, &d| (acc << 32) | u128::from(d)),
    )
}

/// Converts a `u128` into trimmed little-endian limbs.
///
/// # Examples
///
/// ```
/// use algoforge::math::karatsuba::from_u128;
///
/// assert_eq!(from_u128(1 << 40), vec![0, 256]);
/// ```
pub fn from_u128(mut value: u128) -> Vec<u32> {
    let mut out = Vec::new();
    while value > 0 {
        out.push(value as u32);
        value >>= 32;
    }
    out
}

/// Drops trailing zero limbs.
fn trimmed(v: &[u32]) -> &[u32] {
    let len = v.iter().rposition(|&d| d != 0).map_or(0, |i| i + 1);
    &v[..len]
}

/// Splits `v` into its low `m` limbs and the remaining high limbs.
fn split(v: &[u32], m: usize) -> (&[u32], &[u32]) {
    if v.len() <= m {
        (v, &v[..0])
    } else {
        (&v[..m], &v[m..])
    }
}

/// Adds two limb vectors of any lengths.
fn add(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(long.len() + 1);
    let mut carry = 0u64;
    for (i, &digit) in long.iter().enumerate() {
        let other = short.get(i).copied().unwrap_or(0);
        let sum = u64::from(digit) + u64::from(other) + carry;
        out.push(sum as u32);
        carry = sum >> 32;
    }
    if carry != 0 {
        out.push(carry as u32);
    }
    out
}

/// Subtracts `b` from `a`, which must not be smaller. The result may have trailing zeros.
fn sub(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0i64;
    for (i, &digit) in a.iter().enumerate() {
        let other = i64::from(b.get(i).copied().unwrap_or(0));
        let mut diff = i64::from(digit) - other - borrow;
        borrow = 0;
        if diff < 0 {
            diff += 1i64 << 32;
            borrow = 1;
        }
        out.push(diff as u32);
    }
    out
}

/// Multiplies by `B^limbs` (where `B = 2^32`) by prepending zero limbs.
fn shifted(v: &[u32], limbs: usize) -> Vec<u32> {
    if v.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; limbs];
    out.extend_from_slice(v);
    out
}

/// Quadratic long multiplication, used for small inputs.
fn school(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0u32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &y) in b.iter().enumerate() {
            let cur = u64::from(out[i + j]) + u64::from(x) * u64::from(y) + carry;
            out[i + j] = cur as u32;
            carry = cur >> 32;
        }
        out[i + b.len()] = carry as u32;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limbs(x: u64) -> Vec<u32> {
        vec![x as u32, (x >> 32) as u32]
    }

    fn lcg_limbs(seed: &mut u64, len: usize) -> Vec<u32> {
        (0..len)
            .map(|_| {
                *seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                (*seed >> 32) as u32
            })
            .collect()
    }

    #[test]
    fn zero_operands_give_zero() {
        assert!(multiply(&[], &[5]).is_empty());
        assert!(multiply(&[7], &[]).is_empty());
        assert!(multiply(&[0, 0], &[5]).is_empty());
    }

    #[test]
    fn small_products_match_u128() {
        let samples = [
            0u64,
            1,
            2,
            u64::from(u32::MAX),
            1 << 32,
            u64::MAX,
            123_456_789,
        ];
        for &a in &samples {
            for &b in &samples {
                let product = multiply(&limbs(a), &limbs(b));
                assert_eq!(to_u128(&product), Some(u128::from(a) * u128::from(b)));
            }
        }
    }

    #[test]
    fn conversions_round_trip() {
        for x in [0u128, 1, u128::from(u64::MAX), u128::MAX] {
            assert_eq!(to_u128(&from_u128(x)), Some(x));
        }
        assert_eq!(to_u128(&[0, 0, 0, 0, 1]), None);
        assert_eq!(to_u128(&[5, 0, 0, 0, 0]), Some(5));
    }

    #[test]
    fn carries_across_limbs() {
        // (2^32 - 1)^2 = 2^64 - 2^33 + 1, which is [1, 0xFFFF_FFFE] in limbs.
        assert_eq!(multiply(&[u32::MAX], &[u32::MAX]), vec![1, u32::MAX - 1]);
    }

    #[test]
    fn trailing_zero_limbs_are_trimmed() {
        assert_eq!(multiply(&[3, 0, 0], &[2, 0]), vec![6]);
    }

    #[test]
    fn karatsuba_matches_schoolbook_on_large_inputs() {
        let mut seed = 42;
        let a = lcg_limbs(&mut seed, 80);
        let b = lcg_limbs(&mut seed, 45);
        assert_eq!(multiply(&a, &b), trimmed(&school(&a, &b)).to_vec());
        assert_eq!(multiply(&a, &a), trimmed(&school(&a, &a)).to_vec());
    }
}
