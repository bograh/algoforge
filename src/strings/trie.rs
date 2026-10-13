//! Prefix tree (trie) of words.
//!
//! Each node represents a prefix and has one child per next character, so words
//! that share a prefix share nodes. A flag on each node marks where an inserted
//! word ends, which lets prefixes and whole words be distinguished. Children are
//! kept in a `BTreeMap`, so enumeration yields words in sorted order.
//!
//! - Insert and lookup: O(L) for a word of length L (times log of the alphabet)
//! - Space: O(total characters) in the worst case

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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::strings::trie::Trie;
    ///
    /// let mut trie = Trie::new();
    /// trie.insert("car");
    /// assert!(trie.contains("car"));
    /// assert!(!trie.contains("ca"));
    /// ```
    pub fn contains(&self, word: &str) -> bool {
        self.find(word).is_some_and(|node| node.is_word)
    }

    /// Returns `true` when some inserted word starts with `prefix`.
    pub fn has_prefix(&self, prefix: &str) -> bool {
        self.find(prefix).is_some()
    }

    /// Returns every inserted word that starts with `prefix`, in sorted order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::strings::trie::Trie;
    ///
    /// let mut trie = Trie::new();
    /// trie.insert("care");
    /// trie.insert("car");
    /// assert_eq!(trie.words_with_prefix("car"), ["car", "care"]);
    /// ```
    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut words = Vec::new();
        if let Some(node) = self.find(prefix) {
            let mut buffer = prefix.to_string();
            collect_words(node, &mut buffer, &mut words);
        }
        words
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

/// Appends every word below `node` to `out`. `buffer` holds the path to `node`
/// and is restored before returning.
fn collect_words(node: &Node, buffer: &mut String, out: &mut Vec<String>) {
    if node.is_word {
        out.push(buffer.clone());
    }
    for (&c, child) in &node.children {
        buffer.push(c);
        collect_words(child, buffer, out);
        buffer.pop();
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

    #[test]
    fn words_with_prefix_are_sorted() {
        let mut trie = sample();
        trie.insert("carbon");
        assert_eq!(
            trie.words_with_prefix("car"),
            ["car", "carbon", "care", "cart"]
        );
        assert_eq!(trie.words_with_prefix("dog"), ["dog"]);
        assert!(trie.words_with_prefix("z").is_empty());
        assert_eq!(trie.words_with_prefix("").len(), 5);
    }
}
