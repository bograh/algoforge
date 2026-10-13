//! Prefix tree (trie) of words.

use std::collections::BTreeMap;

/// One character position in the trie.
#[derive(Debug, Default)]
struct Node {
    children: BTreeMap<char, Node>,
    is_word: bool,
}

/// A set of words stored as a tree of characters.
#[derive(Debug, Default)]
pub struct Trie {
    root: Node,
}

impl Trie {
    /// Creates an empty trie.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `word` to the trie. Adding the same word twice has no extra effect.
    pub fn insert(&mut self, word: &str) {
        let mut node = &mut self.root;
        for c in word.chars() {
            node = node.children.entry(c).or_default();
        }
        node.is_word = true;
    }

    /// Returns `true` when `word` was inserted.
    pub fn contains(&self, word: &str) -> bool {
        self.find(word).is_some_and(|node| node.is_word)
    }

    /// Returns `true` when some inserted word starts with `prefix`.
    pub fn has_prefix(&self, prefix: &str) -> bool {
        self.find(prefix).is_some()
    }

    /// Walks down the tree along `s`, returning the node reached, if any.
    fn find(&self, s: &str) -> Option<&Node> {
        let mut node = &self.root;
        for c in s.chars() {
            node = node.children.get(&c)?;
        }
        Some(node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Trie {
        let mut trie = Trie::new();
        for word in ["car", "cart", "care", "dog"] {
            trie.insert(word);
        }
        trie
    }

    #[test]
    fn contains_only_inserted_words() {
        let trie = sample();
        assert!(trie.contains("car"));
        assert!(trie.contains("cart"));
        assert!(!trie.contains("ca"));
        assert!(!trie.contains("cars"));
    }

    #[test]
    fn prefixes_are_detected() {
        let trie = sample();
        assert!(trie.has_prefix("ca"));
        assert!(trie.has_prefix("dog"));
        assert!(!trie.has_prefix("cat"));
        assert!(!trie.has_prefix("dogs"));
    }

    #[test]
    fn empty_trie_contains_nothing() {
        let trie = Trie::new();
        assert!(!trie.contains("a"));
        assert!(!trie.has_prefix("a"));
    }

    #[test]
    fn empty_word_can_be_stored() {
        let mut trie = Trie::new();
        assert!(!trie.contains(""));
        trie.insert("");
        assert!(trie.contains(""));
    }

    #[test]
    fn duplicate_inserts_are_harmless() {
        let mut trie = sample();
        trie.insert("car");
        assert!(trie.contains("car"));
        assert!(trie.has_prefix("car"));
    }

    #[test]
    fn stores_non_ascii_characters() {
        let mut trie = Trie::new();
        trie.insert("café");
        assert!(trie.contains("café"));
        assert!(trie.has_prefix("caf"));
    }
}
