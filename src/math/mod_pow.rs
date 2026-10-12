//! Modular exponentiation by squaring.

/// Returns `base^exp mod modulus`, or `None` when `modulus` is zero.
pub fn mod_pow(base: u64, mut exp: u64, modulus: u64) -> Option<u64> {
    if modulus == 0 {
        return None;
    }
    let m = u128::from(modulus);
    let mut result = 1u128;
    let mut b = u128::from(base) % m;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * b % m;
        }
        b = b * b % m;
        exp >>= 1;
    }
    Some(result as u64)
}
