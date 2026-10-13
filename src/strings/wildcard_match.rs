//! Shell-style wildcard matching with `?` and `*`.
//!
//! The matcher walks the pattern and the text together. When a `*` is seen, its
//! position is remembered. On a later mismatch, the matcher returns to that star
//! and lets it absorb one more character. Only the most recent star needs to be
//! revisited, because an earlier star already covers every shorter alternative.
//!
//! - Time: O(n * m) worst case for text length n and pattern length m; O(n + m)
//!   when the pattern has at most one star
//! - Space: O(n + m) for the token and character buffers

/// One element of a compiled pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
    /// A character that must match itself.
    Literal(char),
    /// `?`: exactly one character.
    AnyOne,
    /// `*`: any run of characters, possibly empty.
    AnyRun,
}

/// Splits `pattern` into tokens. A backslash makes the next character a literal,
/// so `\*` and `\?` match those characters. A trailing backslash is a literal too.
fn tokenize(pattern: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        tokens.push(match c {
            '?' => Token::AnyOne,
            '*' => Token::AnyRun,
            '\\' => Token::Literal(chars.next().unwrap_or('\\')),
            other => Token::Literal(other),
        });
    }
    tokens
}

/// Returns `true` when `text` matches `pattern`, where `?` matches exactly one
/// character and `*` matches any run of characters, including an empty one.
/// Use `\?`, `\*` or `\\` to match those characters literally.
///
/// # Examples
///
/// ```
/// use algoforge::strings::wildcard_match::is_match;
///
/// assert!(is_match("h?llo", "hello"));
/// assert!(is_match("*.rs", "lib.rs"));
/// assert!(!is_match(r"a\*c", "abc"));
/// ```
pub fn is_match(pattern: &str, text: &str) -> bool {
    let p = tokenize(pattern);
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0, 0);
    // Index of the most recent `*` token, and the text index it currently absorbs
    // up to. On a mismatch, that star absorbs one more character.
    let mut star: Option<usize> = None;
    let mut star_text = 0;
    while ti < t.len() {
        match p.get(pi) {
            Some(Token::AnyRun) => {
                star = Some(pi);
                star_text = ti;
                pi += 1;
            }
            Some(Token::AnyOne) => {
                pi += 1;
                ti += 1;
            }
            Some(Token::Literal(c)) if *c == t[ti] => {
                pi += 1;
                ti += 1;
            }
            _ => match star {
                Some(s) => {
                    pi = s + 1;
                    star_text += 1;
                    ti = star_text;
                }
                None => return false,
            },
        }
    }
    p[pi..].iter().all(|&token| token == Token::AnyRun)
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

    #[test]
    fn escapes_match_wildcards_literally() {
        assert!(is_match(r"a\*c", "a*c"));
        assert!(!is_match(r"a\*c", "abc"));
        assert!(is_match(r"\?", "?"));
        assert!(!is_match(r"\?", "a"));
        assert!(is_match("a\\", "a\\"));
    }
}
