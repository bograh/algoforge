//! Reverse the order of the words in a string.

/// Returns the words of `text` in reverse order, separated by single spaces.
/// Leading, trailing and repeated whitespace is dropped.
pub fn reverse_words(text: &str) -> String {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    words.reverse();
    words.join(" ")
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
}
