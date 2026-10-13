//! Longest common prefix of a list of strings.
//!
//! The first word is the candidate. Each other word shrinks the candidate to the
//! number of leading bytes they agree on. Comparing bytes is safe because UTF-8
//! encodes the same character identically, so the agreed prefix can only be cut
//! at a character boundary after the final back-off.
//!
//! - Time: O(S) where S is the total length of the words compared with the first
//! - Space: O(1) besides the returned slice, which borrows from the first word

/// Returns the longest prefix shared by every string in `words`. An empty list
/// yields an empty prefix. Accepts any element type that views as `str`, such as
/// `&str`, `String` or `Cow<str>`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::longest_common_prefix::longest_common_prefix;
///
/// assert_eq!(longest_common_prefix(&["flower", "flow", "flight"]), "fl");
/// ```
pub fn longest_common_prefix<S: AsRef<str>>(words: &[S]) -> &str {
    let Some((first, rest)) = words.split_first() else {
        return "";
    };
    let first = first.as_ref();
    let mut end = first.len();
    for word in rest {
        let shared = first
            .bytes()
            .zip(word.as_ref().bytes())
            .take_while(|(x, y)| x == y)
            .count();
        end = end.min(shared);
    }
    // Shared bytes can end in the middle of a multi-byte character; back off.
    while !first.is_char_boundary(end) {
        end -= 1;
    }
    &first[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_prefix_of_several_words() {
        assert_eq!(longest_common_prefix(&["flower", "flow", "flight"]), "fl");
        assert_eq!(
            longest_common_prefix(&["interview", "inter", "interval"]),
            "inter"
        );
    }

    #[test]
    fn no_shared_prefix_gives_empty_string() {
        assert_eq!(longest_common_prefix(&["dog", "racecar", "car"]), "");
        assert_eq!(longest_common_prefix(&["", "abc"]), "");
    }

    #[test]
    fn empty_list_and_single_word() {
        assert_eq!(longest_common_prefix::<&str>(&[]), "");
        assert_eq!(longest_common_prefix(&["alone"]), "alone");
    }

    #[test]
    fn identical_words_return_the_word() {
        assert_eq!(longest_common_prefix(&["ab", "ab", "ab"]), "ab");
    }

    #[test]
    fn never_splits_a_multibyte_character() {
        // The shared bytes "h\xC3" end inside 'é', so only "h" is returned.
        assert_eq!(longest_common_prefix(&["héllo", "hèllo"]), "h");
        assert_eq!(longest_common_prefix(&["héllo", "hélp"]), "hél");
    }

    #[test]
    fn accepts_owned_strings() {
        let words = vec![String::from("prefix-one"), String::from("prefix-two")];
        assert_eq!(longest_common_prefix(&words), "prefix-");
    }
}
