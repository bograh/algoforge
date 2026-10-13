//! Karatsuba multiplication.

/// Below this many limbs the quadratic schoolbook method is faster.
const CUTOFF: usize = 32;

/// Multiplies two unsigned integers stored as little-endian base-2^32 limbs.
///
/// The result has no trailing zero limbs, so zero is an empty vector.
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
