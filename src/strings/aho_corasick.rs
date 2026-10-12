//! Aho-Corasick multi-pattern substring search.
//!
//! The patterns are compiled into a trie. A breadth-first pass adds a failure
//! link from each node to the longest proper suffix of its string that is also a
//! trie node, so a mismatch falls back instead of restarting. Scanning the text
//! once then reports every pattern, including ones that are prefixes or suffixes
//! of others, by walking failure links from the current state.
//!
//! - Build: O(total pattern length * alphabet lookups)
//! - Search: O(n + z), where z is the number of reported matches
//! - Space: O(total pattern length)

use std::collections::{BTreeMap, VecDeque};

/// One occurrence of a pattern inside the searched text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    /// Index of the matched pattern in the slice given to [`AhoCorasick::new`].
    pub pattern: usize,
    /// Byte offset where the occurrence starts.
    pub start: usize,
}

/// A trie node: outgoing edges, the failure link and the patterns ending here.
#[derive(Debug, Default)]
struct Node {
    next: BTreeMap<u8, usize>,
    fail: usize,
    ends: Vec<usize>,
}

/// An automaton that finds every occurrence of many patterns in one pass.
#[derive(Debug)]
pub struct AhoCorasick {
    nodes: Vec<Node>,
    pattern_lens: Vec<usize>,
}

impl AhoCorasick {
    /// Builds the automaton for `patterns`. Empty patterns never match.
    pub fn new(patterns: &[&[u8]]) -> Self {
        let mut nodes = vec![Node::default()];
        for (id, pattern) in patterns.iter().enumerate() {
            let mut state = 0;
            for &b in pattern.iter() {
                state = match nodes[state].next.get(&b) {
                    Some(&child) => child,
                    None => {
                        nodes.push(Node::default());
                        let child = nodes.len() - 1;
                        nodes[state].next.insert(b, child);
                        child
                    }
                };
            }
            if !pattern.is_empty() {
                nodes[state].ends.push(id);
            }
        }

        // Breadth-first pass so every failure link points to a shallower node.
        let mut queue: VecDeque<usize> = nodes[0].next.values().copied().collect();
        while let Some(state) = queue.pop_front() {
            let edges: Vec<(u8, usize)> = nodes[state].next.iter().map(|(&b, &c)| (b, c)).collect();
            for (b, child) in edges {
                let fail = if state == 0 {
                    0
                } else {
                    let mut f = nodes[state].fail;
                    loop {
                        if let Some(&next) = nodes[f].next.get(&b) {
                            break next;
                        }
                        if f == 0 {
                            break 0;
                        }
                        f = nodes[f].fail;
                    }
                };
                nodes[child].fail = fail;
                queue.push_back(child);
            }
        }

        AhoCorasick {
            nodes,
            pattern_lens: patterns.iter().map(|p| p.len()).collect(),
        }
    }

    /// Returns every occurrence of every pattern in `text`, overlaps included.
    /// Matches are reported in the order their end positions are reached.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::strings::aho_corasick::AhoCorasick;
    ///
    /// let ac = AhoCorasick::new(&[b"he", b"she", b"hers"]);
    /// let found = ac.find_all(b"ushers");
    /// assert_eq!(found.len(), 3);
    /// assert_eq!(found[0].start, 1); // "she" ends first
    /// ```
    pub fn find_all(&self, text: &[u8]) -> Vec<Match> {
        let mut matches = Vec::new();
        let mut state = 0;
        for (i, &b) in text.iter().enumerate() {
            state = self.step(state, b);
            // Walk the failure chain to report patterns that end at this byte.
            let mut s = state;
            while s != 0 {
                for &pattern in &self.nodes[s].ends {
                    matches.push(Match {
                        pattern,
                        start: i + 1 - self.pattern_lens[pattern],
                    });
                }
                s = self.nodes[s].fail;
            }
        }
        matches
    }

    /// Reports whether any pattern occurs in `text`, stopping at the first hit.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::strings::aho_corasick::AhoCorasick;
    ///
    /// let ac = AhoCorasick::new(&[b"virus", b"worm"]);
    /// assert!(ac.is_match(b"a worm in the log"));
    /// assert!(!ac.is_match(b"clean file"));
    /// ```
    pub fn is_match(&self, text: &[u8]) -> bool {
        let mut state = 0;
        for &b in text {
            state = self.step(state, b);
            let mut s = state;
            while s != 0 {
                if !self.nodes[s].ends.is_empty() {
                    return true;
                }
                s = self.nodes[s].fail;
            }
        }
        false
    }

    /// Follows one input byte from `state`, falling back along failure links.
    fn step(&self, mut state: usize, b: u8) -> usize {
        loop {
            if let Some(&next) = self.nodes[state].next.get(&b) {
                return next;
            }
            if state == 0 {
                return 0;
            }
            state = self.nodes[state].fail;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sorted `(start, pattern)` pairs, so tests do not depend on report order.
    fn spans(ac: &AhoCorasick, text: &[u8]) -> Vec<(usize, usize)> {
        let mut v: Vec<(usize, usize)> = ac
            .find_all(text)
            .iter()
            .map(|m| (m.start, m.pattern))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn classic_he_she_his_hers() {
        let ac = AhoCorasick::new(&[b"he", b"she", b"his", b"hers"]);
        // "she" at 1, "he" at 2, "hers" at 2.
        assert_eq!(spans(&ac, b"ushers"), [(1, 1), (2, 0), (2, 3)]);
    }

    #[test]
    fn overlapping_patterns_all_reported() {
        let ac = AhoCorasick::new(&[b"a", b"aa"]);
        assert_eq!(spans(&ac, b"aaa"), [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)]);
    }

    #[test]
    fn duplicate_patterns_report_each_index() {
        let ac = AhoCorasick::new(&[b"ab", b"ab"]);
        assert_eq!(spans(&ac, b"ab"), [(0, 0), (0, 1)]);
    }

    #[test]
    fn empty_patterns_never_match() {
        let ac = AhoCorasick::new(&[b"", b"x"]);
        assert_eq!(spans(&ac, b"xx"), [(0, 1), (1, 1)]);
    }

    #[test]
    fn no_matches_and_no_patterns() {
        let ac = AhoCorasick::new(&[b"cat", b"dog"]);
        assert!(ac.find_all(b"bird").is_empty());
        let empty = AhoCorasick::new(&[]);
        assert!(empty.find_all(b"anything").is_empty());
    }

    #[test]
    fn is_match_stops_at_first_hit() {
        let ac = AhoCorasick::new(&[b"needle", b"pin"]);
        assert!(ac.is_match(b"a pin in the haystack"));
        assert!(ac.is_match(b"needle"));
        assert!(!ac.is_match(b"haystack only"));
        assert!(!AhoCorasick::new(&[b""]).is_match(b"text"));
    }
}
