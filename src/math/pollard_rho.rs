//! Pollard's rho factorisation.

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// One run of Floyd's cycle detection on `x -> x^2 + c (mod n)`.
fn rho_attempt(n: u64, c: u64) -> Option<u64> {
    let step = |x: u64| ((u128::from(x) * u128::from(x) + u128::from(c)) % u128::from(n)) as u64;
    let (mut x, mut y, mut d) = (2u64, 2u64, 1u64);
    while d == 1 {
        x = step(x);
        y = step(step(y));
        d = gcd(x.abs_diff(y), n);
    }
    (d != n).then_some(d)
}

/// Returns a nontrivial factor of `n`, or `None` if none was found.
///
/// `n` should be composite: for a prime the search never finds a factor.
pub fn pollard_rho(n: u64) -> Option<u64> {
    if n < 4 {
        return None;
    }
    if n % 2 == 0 {
        return Some(2);
    }
    rho_attempt(n, 1)
}
