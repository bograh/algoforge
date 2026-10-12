//! Aho-Corasick multi-pattern substring search.

/// One occurrence of a pattern inside the searched text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    /// Index of the matched pattern in the slice given to [`AhoCorasick::new`].
    pub pattern: usize,
    /// Byte offset where the occurrence starts.
    pub start: usize,
}

/// An automaton that finds every occurrence of many patterns in one pass.
pub struct AhoCorasick;

impl AhoCorasick {
    /// Builds the automaton for `patterns`. Empty patterns never match.
    pub fn new(_patterns: &[&[u8]]) -> Self {
        todo!()
    }

    /// Returns every occurrence of every pattern in `text`, overlaps included.
    pub fn find_all(&self, _text: &[u8]) -> Vec<Match> {
        todo!()
    }
}
