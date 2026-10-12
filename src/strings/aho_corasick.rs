//! Aho-Corasick multi-pattern substring search.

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
