//! Jaro and Jaro-Winkler string similarity.

/// Returns the Jaro similarity of `a` and `b`, in `[0, 1]`.
///
/// Two empty strings are identical (1.0). An empty string and a non-empty one
/// have no similarity (0.0).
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
/// Adds a bonus for up to four characters of common prefix, scaled by 0.1.
pub fn jaro_winkler_similarity(a: &str, b: &str) -> f64 {
    let j = jaro_similarity(a, b);
    let prefix = a
        .chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y)
        .take(4)
        .count();
    j + prefix as f64 * 0.1 * (1.0 - j)
}
