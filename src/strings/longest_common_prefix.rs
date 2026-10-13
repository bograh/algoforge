//! Longest common prefix of a list of strings.

/// Returns the longest prefix shared by every string in `words`. An empty list
/// yields an empty prefix.
pub fn longest_common_prefix<'a>(words: &[&'a str]) -> &'a str {
    let Some((&first, rest)) = words.split_first() else {
        return "";
    };
    let mut end = first.len();
    for word in rest {
        let shared = first
            .bytes()
            .zip(word.bytes())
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
