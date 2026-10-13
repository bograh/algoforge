//! Reverse the order of the words in a string.

/// Returns the words of `text` in reverse order, separated by single spaces.
/// Leading, trailing and repeated whitespace is dropped.
pub fn reverse_words(text: &str) -> String {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    words.reverse();
    words.join(" ")
}
