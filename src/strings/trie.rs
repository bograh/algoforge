//! Prefix tree (trie) of words.

/// A set of words stored as a tree of characters.
#[derive(Debug, Default)]
pub struct Trie {
    _root: (),
}

impl Trie {
    /// Creates an empty trie.
    pub fn new() -> Self {
        todo!()
    }

    /// Adds `word` to the trie. Adding the same word twice has no extra effect.
    pub fn insert(&mut self, _word: &str) {
        todo!()
    }

    /// Returns `true` when `word` was inserted.
    pub fn contains(&self, _word: &str) -> bool {
        todo!()
    }

    /// Returns `true` when some inserted word starts with `prefix`.
    pub fn has_prefix(&self, _prefix: &str) -> bool {
        todo!()
    }
}
