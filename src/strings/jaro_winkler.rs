//! Jaro and Jaro-Winkler string similarity.
//!
//! Jaro counts characters that match within a sliding window of
//! `max(|a|, |b|) / 2 - 1` positions. Matched characters that appear in a
//! different order count as half-transpositions. With `m` matches and `t`
//! transpositions, `jaro = (m / |a| + m / |b| + (m - t) / m) / 3`. Jaro-Winkler
//! then rewards a shared prefix of up to four characters with a bonus of
//! `0.1 * prefix * (1 - jaro)`, applied only when the Jaro score exceeds 0.7.
//!
//! - Time: O(|a| * w + |b|) for window size w, usually O(|a| * |b|) worst case
//! - Space: O(|a| + |b|)

/// Jaro-Winkler applies its prefix bonus only above this Jaro score.
const BOOST_THRESHOLD: f64 = 0.7;

/// Weight of each common prefix character in the Winkler bonus.
const PREFIX_SCALE: f64 = 0.1;

/// Returns the Jaro similarity of `a` and `b`, in `[0, 1]`.
///
/// Two empty strings are identical (1.0). An empty string and a non-empty one
/// have no similarity (0.0).
///
/// # Examples
///
/// ```
/// use algoforge::strings::jaro_winkler::jaro_similarity;
///
/// assert!((jaro_similarity("MARTHA", "MARHTA") - 0.944).abs() < 1e-3);
/// ```
pub fn jaro_similarity(a: &str, b: &str) -> f64 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let window = (a.len().max(b.len()) / 2).saturating_sub(1);
    let mut a_matched = vec![false; a.len()];
    let mut b_matched = vec![false; b.len()];
    let mut matches = 0;
    for (i, &ca) in a.iter().enumerate() {
        let lo = i.saturating_sub(window);
        let hi = (i + window + 1).min(b.len());
        let found = (lo..hi).find(|&j| !b_matched[j] && b[j] == ca);
        if let Some(j) = found {
            a_matched[i] = true;
            b_matched[j] = true;
            matches += 1;
        }
    }
    if matches == 0 {
        return 0.0;
    }
    let a_seq = a
        .iter()
        .zip(&a_matched)
        .filter_map(|(c, &m)| m.then_some(*c));
    let b_seq = b
        .iter()
        .zip(&b_matched)
        .filter_map(|(c, &m)| m.then_some(*c));
    let half_transpositions = a_seq.zip(b_seq).filter(|(x, y)| x != y).count();
    let m = matches as f64;
    let t = half_transpositions as f64 / 2.0;
    (m / a.len() as f64 + m / b.len() as f64 + (m - t) / m) / 3.0
}

/// Returns the Jaro-Winkler similarity of `a` and `b`, in `[0, 1]`.
///
/// Adds a bonus for up to four characters of common prefix, but only when the
/// Jaro score is already above 0.7, so weakly similar strings are not inflated.
///
/// # Examples
///
/// ```
/// use algoforge::strings::jaro_winkler::jaro_winkler_similarity;
///
/// let s = jaro_winkler_similarity("MARTHA", "MARHTA");
/// assert!((s - 0.961).abs() < 1e-3);
/// ```
pub fn jaro_winkler_similarity(a: &str, b: &str) -> f64 {
    let j = jaro_similarity(a, b);
    if j <= BOOST_THRESHOLD {
        return j;
    }
    let prefix = a
        .chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y)
        .take(4)
        .count();
    j + prefix as f64 * PREFIX_SCALE * (1.0 - j)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-3;

    #[test]
    fn martha_marhta_reference_value() {
        let s = jaro_winkler_similarity("MARTHA", "MARHTA");
        assert!((s - 0.961).abs() < EPS);
        assert!((jaro_similarity("MARTHA", "MARHTA") - 0.944).abs() < EPS);
    }

    #[test]
    fn dwayne_duane_reference_value() {
        let s = jaro_winkler_similarity("DWAYNE", "DUANE");
        assert!((s - 0.840).abs() < EPS);
    }

    #[test]
    fn dixon_dicksonx_reference_value() {
        let s = jaro_winkler_similarity("DIXON", "DICKSONX");
        assert!((s - 0.813).abs() < EPS);
    }

    #[test]
    fn identical_strings_have_similarity_one() {
        assert!((jaro_winkler_similarity("crate", "crate") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn disjoint_strings_have_similarity_zero() {
        assert!(jaro_similarity("abc", "xyz").abs() < 1e-12);
    }

    #[test]
    fn empty_strings() {
        assert!((jaro_similarity("", "") - 1.0).abs() < 1e-12);
        assert!(jaro_similarity("", "abc").abs() < 1e-12);
        assert!(jaro_similarity("abc", "").abs() < 1e-12);
    }

    #[test]
    fn similarity_is_symmetric() {
        let ab = jaro_winkler_similarity("DWAYNE", "DUANE");
        let ba = jaro_winkler_similarity("DUANE", "DWAYNE");
        assert!((ab - ba).abs() < 1e-12);
    }

    #[test]
    fn weak_matches_get_no_prefix_bonus() {
        // Jaro is 2/3 here, below the 0.7 threshold, so the shared "ab" prefix
        // must not raise the score.
        let s = jaro_winkler_similarity("abcd", "abxx");
        assert!((s - 2.0 / 3.0).abs() < 1e-12);
    }
}
