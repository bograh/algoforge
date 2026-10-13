//! Minimum window substring: the shortest substring containing every character of a target.

use std::collections::HashMap;

/// Returns the shortest substring of `s` that contains every character of `t`,
/// counting repeated characters, or `None` if no such substring exists.
///
/// When several windows share the minimum length, the leftmost one is returned.
pub fn minimum_window<'a>(s: &'a str, t: &str) -> Option<&'a str> {
    if t.is_empty() {
        return None;
    }
    let mut need: HashMap<char, usize> = HashMap::new();
    for c in t.chars() {
        *need.entry(c).or_insert(0) += 1;
    }

    // Byte offset and character of every position; slicing uses the offsets.
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut have: HashMap<char, usize> = HashMap::new();
    // Units of `need` not yet covered by the current window.
    let mut missing: usize = need.values().sum();
    let mut best: Option<(usize, usize)> = None;
    let mut left = 0;

    for (right, &(_, c)) in chars.iter().enumerate() {
        if let Some(&wanted) = need.get(&c) {
            let count = have.entry(c).or_insert(0);
            if *count < wanted {
                missing -= 1;
            }
            *count += 1;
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
            if let Some(&wanted) = need.get(&d) {
                if let Some(count) = have.get_mut(&d) {
                    *count -= 1;
                    if *count < wanted {
                        missing += 1;
                    }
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
}
