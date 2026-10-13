//! Regular expression matching with `.` and `*`.
//!
//! A small regex engine for two operators: `.` matches any character and `x*`
//! matches zero or more copies of `x`. Matching is anchored at both ends, so the
//! whole text must match.
//!
//! The pattern is parsed into atoms. The matcher keeps the set of text positions
//! reachable after each atom, one bit per position, instead of backtracking. A
//! starred atom closes that set under repetition in a single left-to-right pass.
//! The search stops early once the set is empty.
//!
//! - Time: O(p * t), where `p` is the number of atoms and `t` the text length
//! - Space: O(t) for the position set
//!
//! Patterns can be pathological for backtracking engines. This approach never
//! takes exponential time.

/// Errors reported for malformed patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegexError {
    /// A `*` has no preceding character to repeat, or follows another `*`.
    DanglingStar,
}

/// One pattern element: a literal character or `.` (`None`), optionally starred.
#[derive(Clone, Copy)]
struct Atom {
    ch: Option<char>,
    star: bool,
}

impl Atom {
    fn matches(self, c: char) -> bool {
        match self.ch {
            None => true,
            Some(expected) => expected == c,
        }
    }
}

/// Returns whether the whole `text` matches `pattern`.
///
/// `.` matches any single character and `x*` matches zero or more copies of
/// the character `x`. Every other character matches itself. Returns an error
/// if a `*` is not preceded by a character, or follows another `*`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::regex_match::regex_match;
///
/// assert_eq!(regex_match("ab*c", "abbbc"), Ok(true));
/// assert_eq!(regex_match("a.c", "ac"), Ok(false));
/// assert_eq!(regex_match(".*", ""), Ok(true));
/// ```
pub fn regex_match(pattern: &str, text: &str) -> Result<bool, RegexError> {
    let atoms = parse(pattern)?;
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();

    // reach[j]: the atoms processed so far can match exactly chars[..j].
    let mut reach = vec![false; n + 1];
    reach[0] = true;
    for atom in atoms {
        let mut next = vec![false; n + 1];
        if atom.star {
            // Zero copies keep every current position; more copies extend them.
            next.copy_from_slice(&reach);
        }
        for (j, &c) in chars.iter().enumerate() {
            let can_consume = if atom.star { next[j] } else { reach[j] };
            if can_consume && atom.matches(c) {
                next[j + 1] = true;
            }
        }
        // Once no position is reachable, the remaining atoms cannot help.
        if !next.iter().any(|&r| r) {
            return Ok(false);
        }
        reach = next;
    }
    Ok(reach[n])
}

fn parse(pattern: &str) -> Result<Vec<Atom>, RegexError> {
    let mut atoms: Vec<Atom> = Vec::new();
    for c in pattern.chars() {
        if c == '*' {
            match atoms.last_mut() {
                Some(last) if !last.star => last.star = true,
                _ => return Err(RegexError::DanglingStar),
            }
        } else {
            let ch = if c == '.' { None } else { Some(c) };
            atoms.push(Atom { ch, star: false });
        }
    }
    Ok(atoms)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Direct recursive matcher, used as the reference.
    fn naive(atoms: &[Atom], text: &[char]) -> bool {
        match atoms.split_first() {
            None => text.is_empty(),
            Some((atom, rest)) => {
                if atom.star {
                    naive(rest, text)
                        || (!text.is_empty() && atom.matches(text[0]) && naive(atoms, &text[1..]))
                } else {
                    !text.is_empty() && atom.matches(text[0]) && naive(rest, &text[1..])
                }
            }
        }
    }

    #[test]
    fn literals_and_dots() {
        assert_eq!(regex_match("a.c", "abc"), Ok(true));
        assert_eq!(regex_match("a.c", "ac"), Ok(false));
        assert_eq!(regex_match("ab", "abc"), Ok(false));
        assert_eq!(regex_match("", ""), Ok(true));
        assert_eq!(regex_match("", "x"), Ok(false));
    }

    #[test]
    fn star_repeats_the_previous_character() {
        assert_eq!(regex_match("a*b", "b"), Ok(true));
        assert_eq!(regex_match("a*b", "aaab"), Ok(true));
        assert_eq!(regex_match("a*b", "aaa"), Ok(false));
        assert_eq!(regex_match("ab*c", "ac"), Ok(true));
        assert_eq!(regex_match("ab*c", "abbbc"), Ok(true));
    }

    #[test]
    fn dot_star_matches_anything() {
        assert_eq!(regex_match(".*", ""), Ok(true));
        assert_eq!(regex_match(".*", "anything at all"), Ok(true));
        assert_eq!(regex_match("a.*z", "az"), Ok(true));
        assert_eq!(regex_match("a.*z", "abcz!"), Ok(false));
    }

    #[test]
    fn rejects_dangling_stars() {
        assert_eq!(regex_match("*a", "a"), Err(RegexError::DanglingStar));
        assert_eq!(regex_match("a**", "a"), Err(RegexError::DanglingStar));
    }

    #[test]
    fn stops_early_when_no_match_is_possible() {
        // The first atom already fails, so the rest of the pattern is irrelevant.
        assert_eq!(regex_match("xyz*.*", "abc"), Ok(false));
    }

    #[test]
    fn matches_naive_matcher_on_pseudo_random_inputs() {
        // Fixed-seed LCG keeps the cases deterministic.
        let mut state: u64 = 0x2f1e_9d3c_8b7a_6054;
        let mut next = move |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        let pattern_chars = ['a', 'b', '.', '*'];
        let text_chars = ['a', 'b'];
        for _ in 0..500 {
            let plen = next(6) as usize;
            let pattern: String = (0..plen).map(|_| pattern_chars[next(4) as usize]).collect();
            let tlen = next(7) as usize;
            let text: Vec<char> = (0..tlen).map(|_| text_chars[next(2) as usize]).collect();
            let text_str: String = text.iter().collect();
            if let Ok(atoms) = parse(&pattern) {
                let expected = naive(&atoms, &text);
                assert_eq!(
                    regex_match(&pattern, &text_str),
                    Ok(expected),
                    "pattern {pattern:?} text {text_str:?}"
                );
            } else {
                assert_eq!(
                    regex_match(&pattern, &text_str),
                    Err(RegexError::DanglingStar)
                );
            }
        }
    }
}
