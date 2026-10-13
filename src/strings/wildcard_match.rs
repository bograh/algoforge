//! Shell-style wildcard matching with `?` and `*`.

/// Returns `true` when `text` matches `pattern`, where `?` matches exactly one
/// character and `*` matches any run of characters, including an empty one.
pub fn is_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0, 0);
    // Position of the most recent '*' in the pattern, and the text index it
    // currently absorbs up to. On a mismatch, the star absorbs one more character.
    let mut star: Option<usize> = None;
    let mut star_text = 0;
    while ti < t.len() {
        if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            star_text = ti;
            pi += 1;
        } else if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            star_text += 1;
            ti = star_text;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_mark_matches_one_character() {
        assert!(is_match("h?llo", "hello"));
        assert!(!is_match("h?llo", "hllo"));
        assert!(!is_match("?", ""));
    }

    #[test]
    fn star_matches_any_run() {
        assert!(is_match("h*o", "hello"));
        assert!(is_match("*", ""));
        assert!(is_match("*", "anything"));
        assert!(!is_match("a*", "b"));
    }

    #[test]
    fn stars_backtrack_correctly() {
        assert!(is_match("a*b*c", "aXXbYYc"));
        assert!(is_match("*a*b*", "xaybz"));
        assert!(!is_match("*x", "xxxy"));
        assert!(is_match("*ab", "aabab"));
    }

    #[test]
    fn literal_patterns_must_match_exactly() {
        assert!(is_match("", ""));
        assert!(is_match("ab", "ab"));
        assert!(!is_match("ab", "abc"));
        assert!(!is_match("", "a"));
    }

    #[test]
    fn non_ascii_characters_count_as_one() {
        assert!(is_match("caf?", "café"));
    }
}
