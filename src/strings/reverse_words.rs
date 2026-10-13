//! Reverse the order of the words in a string.
//!
//! Words are maximal runs of non-whitespace characters. [`reverse_words`]
//! splits on whitespace, reverses the list, and joins it with single spaces.
//! [`reverse_each_word`] keeps the original layout and only reverses the
//! characters inside each word.
//!
//! - Time: O(n) for both functions
//! - Space: O(n) for the output string; `reverse_words` also holds O(w) word slices

/// Returns the words of `text` in reverse order, separated by single spaces.
/// Leading, trailing and repeated whitespace is dropped.
///
/// # Examples
///
/// ```
/// use algoforge::strings::reverse_words::reverse_words;
///
/// assert_eq!(reverse_words("the sky is blue"), "blue is sky the");
/// ```
pub fn reverse_words(text: &str) -> String {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    words.reverse();
    words.join(" ")
}

/// Reverses the characters inside every word while keeping the whitespace and
/// the word order exactly as they were, e.g. `"hello world"` becomes `"olleh dlrow"`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::reverse_words::reverse_each_word;
///
/// assert_eq!(reverse_each_word("a  b"), "a  b");
/// ```
pub fn reverse_each_word(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut word: Vec<char> = Vec::new();
    for c in text.chars() {
        if c.is_whitespace() {
            flush_word(&mut word, &mut out);
            out.push(c);
        } else {
            word.push(c);
        }
    }
    flush_word(&mut word, &mut out);
    out
}

/// Appends `word` to `out` back to front and clears it.
fn flush_word(word: &mut Vec<char>, out: &mut String) {
    out.extend(word.drain(..).rev());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverses_a_sentence() {
        assert_eq!(reverse_words("the sky is blue"), "blue is sky the");
    }

    #[test]
    fn collapses_extra_whitespace() {
        assert_eq!(reverse_words("  hello   world  "), "world hello");
        assert_eq!(reverse_words("a\tb\n c"), "c b a");
    }

    #[test]
    fn empty_and_single_word() {
        assert_eq!(reverse_words(""), "");
        assert_eq!(reverse_words("   "), "");
        assert_eq!(reverse_words("one"), "one");
    }

    #[test]
    fn keeps_words_intact_with_unicode() {
        assert_eq!(reverse_words("héllo wörld"), "wörld héllo");
    }

    #[test]
    fn reversing_twice_restores_normalised_text() {
        let once = reverse_words("alpha beta gamma");
        assert_eq!(reverse_words(&once), "alpha beta gamma");
    }

    #[test]
    fn reverse_each_word_keeps_layout() {
        assert_eq!(reverse_each_word("hello world"), "olleh dlrow");
        assert_eq!(reverse_each_word("a  b\tc"), "a  b\tc");
        assert_eq!(reverse_each_word("héllo"), "olléh");
        assert_eq!(reverse_each_word(""), "");
    }
}
