//! Rabin-Karp substring search with a rolling hash.

/// Radix used by the polynomial hash (one step per byte value).
const BASE: u64 = 256;
/// Prime modulus keeping hash values small enough to multiply without overflow.
const MODULUS: u64 = 1_000_000_007;

/// Returns the starting index of every occurrence of `pattern` in `text`,
/// including overlapping occurrences. An empty pattern matches nothing.
pub fn find_all(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    let (n, m) = (text.len(), pattern.len());
    if m == 0 || m > n {
        return Vec::new();
    }
    // Weight of the byte that leaves the window when it slides forward.
    let high = pow_mod(BASE, (m - 1) as u64);
    let target = hash(pattern);
    let mut current = hash(&text[..m]);
    let mut matches = Vec::new();
    for start in 0..=n - m {
        // Equal hashes only suggest a match, so confirm it byte for byte.
        if current == target && &text[start..start + m] == pattern {
            matches.push(start);
        }
        if start + m < n {
            current = roll(current, text[start], text[start + m], high);
        }
    }
    matches
}

/// Polynomial hash of `bytes` modulo `MODULUS`.
fn hash(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |h, &b| (h * BASE + u64::from(b)) % MODULUS)
}

/// Slides the window one byte right: removes `outgoing` and appends `incoming`.
fn roll(h: u64, outgoing: u8, incoming: u8, high: u64) -> u64 {
    let without = (h + MODULUS - u64::from(outgoing) * high % MODULUS) % MODULUS;
    (without * BASE + u64::from(incoming)) % MODULUS
}

/// Computes `base^exp` modulo `MODULUS` by repeated squaring.
fn pow_mod(mut base: u64, mut exp: u64) -> u64 {
    let mut result = 1;
    base %= MODULUS;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % MODULUS;
        }
        base = base * base % MODULUS;
        exp >>= 1;
    }
    result
}
