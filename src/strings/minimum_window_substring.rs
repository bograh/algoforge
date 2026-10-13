//! Minimum window substring: the shortest substring containing every character of a target.
//!
//! A window `[left, right]` is valid when it contains at least as many copies of
//! each character as the target does. The right end moves forward one character
//! at a time. Each time the window becomes valid, the left end moves forward as
//! far as it can while staying valid, recording the best window seen so far.
//!
//! A counter of how many required units are still missing lets each step check
//! validity in constant time, instead of recounting the window.
//!
//! - Time: O(n + m), where `n` is the length of `s` and `m` of `t`, for
//!   expected constant-time hashing of non-ASCII characters
//! - Space: O(n) for the character offsets and O(1) extra for ASCII counts
//!
//! Positions are tracked as `char` indices and returned as byte slices of the
//! input, so the function works on any UTF-8 text.

use std::collections::HashMap;

/// Character counts with a direct array for ASCII, which covers most text.
struct Counter {
    ascii: [usize; 128],
    other: HashMap<char, usize>,
}

// Arrays longer than 32 elements do not implement `Default`, so derive is not available.
impl Default for Counter {
    fn default() -> Self {
        Counter {
            ascii: [0; 128],
            other: HashMap::new(),
        }
    }
}

impl Counter {
    fn get(&self, c: char) -> usize {
        if c.is_ascii() {
            self.ascii[c as usize]
        } else {
            self.other.get(&c).copied().unwrap_or(0)
        }
    }

    fn add(&mut self, c: char) {
        let slot = if c.is_ascii() {
            &mut self.ascii[c as usize]
        } else {
            self.other.entry(c).or_insert(0)
        };
        *slot += 1;
    }

    fn remove(&mut self, c: char) {
        let slot = if c.is_ascii() {
            &mut self.ascii[c as usize]
        } else {
            self.other.entry(c).or_insert(0)
        };
        *slot -= 1;
    }
}

/// Returns the shortest substring of `s` that contains every character of `t`,
/// counting repeated characters, or `None` if no such substring exists.
///
/// When several windows share the minimum length, the leftmost one is returned.
/// An empty `t` returns `None`, since there is no window to report.
///
/// # Examples
///
/// ```
/// use algoforge::strings::minimum_window_substring::minimum_window;
///
/// assert_eq!(minimum_window("ADOBECODEBANC", "ABC"), Some("BANC"));
/// assert_eq!(minimum_window("a", "aa"), None);
/// ```
pub fn minimum_window<'a>(s: &'a str, t: &str) -> Option<&'a str> {
    if t.is_empty() {
        return None;
    }
    let mut need = Counter::default();
    for c in t.chars() {
        need.add(c);
    }

    // Byte offset and character of every position; slicing uses the offsets.
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut have = Counter::default();
    // Units of `need` not yet covered by the current window.
    let mut missing = t.chars().count();
    let mut best: Option<(usize, usize)> = None;
    let mut left = 0;

    for (right, &(_, c)) in chars.iter().enumerate() {
        if need.get(c) > 0 {
            if have.get(c) < need.get(c) {
                missing -= 1;
            }
            have.add(c);
        }

        while missing == 0 {
            let better = match best {
                None => true,
                Some((l, r)) => right - left < r - l,
            };
            if better {
                best = Some((left, right));
            }
            let d = chars[left].1;
            if need.get(d) > 0 {
                have.remove(d);
                if have.get(d) < need.get(d) {
                    missing += 1;
                }
            }
            left += 1;
        }
    }

    let (l, r) = best?;
    let start = chars[l].0;
    let end = chars.get(r + 1).map_or(s.len(), |&(offset, _)| offset);
    Some(&s[start..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks every substring; keeps the leftmost shortest one that covers `t`.
    fn brute_force<'a>(s: &'a str, t: &str) -> Option<&'a str> {
        let mut want: HashMap<char, usize> = HashMap::new();
        for c in t.chars() {
            *want.entry(c).or_insert(0) += 1;
        }
        let offsets: Vec<usize> = s
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(s.len()))
            .collect();
        let count_chars = offsets.len() - 1;
        let mut best: Option<&str> = None;
        for l in 0..count_chars {
            for r in l + 1..=count_chars {
                let sub = &s[offsets[l]..offsets[r]];
                let covers = want
                    .iter()
                    .all(|(&c, &k)| sub.chars().filter(|&x| x == c).count() >= k);
                let shorter = match best {
                    None => true,
                    Some(b) => sub.chars().count() < b.chars().count(),
                };
                if covers && shorter {
                    best = Some(sub);
                }
            }
        }
        best
    }

    #[test]
    fn classic_example() {
        assert_eq!(minimum_window("ADOBECODEBANC", "ABC"), Some("BANC"));
    }

    #[test]
    fn exact_and_missing_cases() {
        assert_eq!(minimum_window("a", "a"), Some("a"));
        assert_eq!(minimum_window("a", "aa"), None);
        assert_eq!(minimum_window("abc", "d"), None);
        assert_eq!(minimum_window("abc", ""), None);
    }

    #[test]
    fn repeated_characters_must_all_be_covered() {
        assert_eq!(minimum_window("aab", "aa"), Some("aa"));
        assert_eq!(minimum_window("ab", "bb"), None);
        assert_eq!(minimum_window("xaabbbb", "abb"), Some("abb"));
    }

    #[test]
    fn returns_leftmost_among_equal_windows() {
        assert_eq!(minimum_window("abxab", "ab"), Some("ab"));
    }

    #[test]
    fn handles_multibyte_characters() {
        assert_eq!(minimum_window("héllo wörld", "öw"), Some("wö"));
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_strings() {
        // Fixed-seed LCG keeps the strings deterministic.
        let mut state: u64 = 0x6c07_8965_1f23_4a77;
        let mut next = move |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        for _ in 0..300 {
            let slen = next(12) as usize;
            let s: String = (0..slen)
                .map(|_| if next(2) == 0 { 'a' } else { 'b' })
                .collect();
            let tlen = 1 + next(4) as usize;
            let t: String = (0..tlen)
                .map(|_| if next(2) == 0 { 'a' } else { 'b' })
                .collect();
            assert_eq!(
                minimum_window(&s, &t),
                brute_force(&s, &t),
                "s={s:?} t={t:?}"
            );
        }
    }

    #[test]
    fn counts_non_ascii_characters() {
        assert_eq!(minimum_window("ééaé", "éé"), Some("éé"));
        assert_eq!(minimum_window("aéé", "éé"), Some("éé"));
    }
}
