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
