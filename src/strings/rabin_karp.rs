//! Rabin-Karp substring search with a rolling hash.
//!
//! The hash of the pattern is compared against the hash of every window of the
//! text. The window hash is updated in constant time when it slides one byte to
//! the right by removing the outgoing byte and appending the incoming one. Since
//! different strings can share a hash, every hash hit is confirmed byte by byte.
//!
//! - Time: O(n + m) expected, O(n * m) worst case when many hashes collide
//! - Space: O(1) besides the returned positions
//! - Overlapping matches are reported

/// Radix used by the polynomial hash (one step per byte value).
const BASE: u64 = 256;
/// Prime modulus keeping hash values small enough to multiply without overflow.
const MODULUS: u64 = 1_000_000_007;

/// Returns the starting index of every occurrence of `pattern` in `text`,
/// including overlapping occurrences. An empty pattern matches nothing.
///
/// # Examples
///
/// ```
/// use algoforge::strings::rabin_karp::find_all;
///
/// assert_eq!(find_all(b"abracadabra", b"abra"), [0, 7]);
/// ```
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

/// Counts the occurrences of `pattern` in `text`, overlapping ones included.
///
/// # Examples
///
/// ```
/// use algoforge::strings::rabin_karp::count_occurrences;
///
/// assert_eq!(count_occurrences(b"aaaa", b"aa"), 3);
/// ```
pub fn count_occurrences(text: &[u8], pattern: &[u8]) -> usize {
    find_all(text, pattern).len()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Quadratic reference implementation used to cross-check the rolling hash.
    fn naive(text: &[u8], pattern: &[u8]) -> Vec<usize> {
        if pattern.is_empty() || pattern.len() > text.len() {
            return Vec::new();
        }
        (0..=text.len() - pattern.len())
            .filter(|&i| &text[i..i + pattern.len()] == pattern)
            .collect()
    }

    #[test]
    fn finds_overlapping_occurrences() {
        assert_eq!(find_all(b"aaaa", b"aa"), [0, 1, 2]);
        assert_eq!(find_all(b"abracadabra", b"abra"), [0, 7]);
    }

    #[test]
    fn single_byte_and_full_length_patterns() {
        assert_eq!(find_all(b"banana", b"a"), [1, 3, 5]);
        assert_eq!(find_all(b"same", b"same"), [0]);
    }

    #[test]
    fn no_match_when_absent_or_longer() {
        assert!(find_all(b"abcdef", b"xyz").is_empty());
        assert!(find_all(b"ab", b"abc").is_empty());
        assert!(find_all(b"text", b"").is_empty());
    }

    #[test]
    fn agrees_with_naive_search_on_pseudo_random_text() {
        // Fixed-seed LCG over a tiny alphabet so many windows nearly match.
        let mut state: u64 = 42;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            b"ab"[(state >> 33) as usize % 2]
        };
        let text: Vec<u8> = (0..2000).map(|_| next()).collect();
        for len in 1..6 {
            let pattern: Vec<u8> = (0..len).map(|_| next()).collect();
            assert_eq!(find_all(&text, &pattern), naive(&text, &pattern));
        }
    }

    #[test]
    fn count_occurrences_includes_overlaps() {
        assert_eq!(count_occurrences(b"aaaa", b"aa"), 3);
        assert_eq!(count_occurrences(b"abc", b"x"), 0);
        assert_eq!(count_occurrences(b"abc", b""), 0);
    }
}
