//! Trailing zeros of factorials.

/// Returns the exponent of the prime `p` in `n!` (Legendre's formula).
fn legendre(n: u64, p: u64) -> u64 {
    let mut total = 0;
    let mut m = n / p;
    while m > 0 {
        total += m;
        m /= p;
    }
    total
}

/// Splits `base` into prime powers `(p, e)` by trial division.
fn prime_factors(mut base: u64) -> Vec<(u64, u64)> {
    let mut factors = Vec::new();
    let mut p = 2;
    while p <= base / p {
        let mut exponent = 0;
        while base % p == 0 {
            base /= p;
            exponent += 1;
        }
        if exponent > 0 {
            factors.push((p, exponent));
        }
        p += 1;
    }
    if base > 1 {
        factors.push((base, 1));
    }
    factors
}

/// Returns the number of trailing decimal zeros of `n!`.
pub fn trailing_zeros(n: u64) -> u64 {
    // Each zero needs a factor 2 and a factor 5, and factors of 5 are the scarcer ones.
    legendre(n, 5)
}

/// Returns the number of trailing zeros of `n!` written in `base`.
///
/// Returns `None` if `base` is less than 2.
pub fn trailing_zeros_in_base(n: u64, base: u64) -> Option<u64> {
    if base < 2 {
        return None;
    }
    // A zero needs e copies of each prime p dividing base, so the answer is the
    // smallest floor(v_p(n!) / e) over those primes.
    prime_factors(base)
        .into_iter()
        .map(|(p, e)| legendre(n, p) / e)
        .min()
}
