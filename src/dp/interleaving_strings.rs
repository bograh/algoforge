//! Interleaving strings.

/// Returns `true` if `c` can be formed by interleaving `a` and `b`, keeping the order of each.
pub fn is_interleave(a: &str, b: &str, c: &str) -> bool {
    let (a, b, c) = (a.as_bytes(), b.as_bytes(), c.as_bytes());
    let (m, n) = (a.len(), b.len());
    if m + n != c.len() {
        return false;
    }
    // reach[i][j] is true when a[..i] and b[..j] can interleave to form c[..i + j].
    let mut reach = vec![vec![false; n + 1]; m + 1];
    reach[0][0] = true;
    for i in 0..=m {
        for j in 0..=n {
            if i == 0 && j == 0 {
                continue;
            }
            let k = i + j - 1;
            let from_a = i > 0 && reach[i - 1][j] && a[i - 1] == c[k];
            let from_b = j > 0 && reach[i][j - 1] && b[j - 1] == c[k];
            reach[i][j] = from_a || from_b;
        }
    }
    reach[m][n]
}
