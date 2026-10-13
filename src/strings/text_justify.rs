//! Full text justification into fixed-width lines.
//!
//! Words are packed greedily: each line takes as many words as fit with one
//! space between neighbours. Every line except the last is then padded so it
//! is exactly `width` characters wide. The spaces are shared across the gaps
//! as evenly as possible, and the leftmost gaps take any remainder. The last
//! line, and any line holding a single word, is left aligned instead.
//!
//! Widths are counted in `char`s, not bytes. If a word is longer than the
//! width, no layout exists and the functions return `None`.
//!
//! - Time: O(n + L * width) for n words producing L lines, which is linear
//!   in the size of the output
//! - Space: O(width) per line for the output, plus O(1) working state

/// Packs words greedily into lines of exactly `width` characters, padding
/// gaps so both margins align.
///
/// Returns `None` if any word is wider than `width`. An empty word list gives
/// an empty vector.
///
/// # Examples
///
/// ```
/// use algoforge::strings::text_justify::text_justify;
///
/// let lines = text_justify(&["a", "b", "c", "d", "e"], 6).unwrap();
/// assert_eq!(lines, ["a  b c", "d e   "]);
/// ```
pub fn text_justify<S: AsRef<str>>(words: &[S], width: usize) -> Option<Vec<String>> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < words.len() {
        // Grow the line while the words plus single spaces still fit.
        let mut end = start;
        let mut letters = 0;
        while end < words.len() {
            let w = words[end].as_ref().chars().count();
            let needed = letters + w + (end - start);
            if needed > width {
                break;
            }
            letters += w;
            end += 1;
        }
        if end == start {
            return None;
        }
        let is_last = end == words.len();
        lines.push(render_line(&words[start..end], width, is_last));
        start = end;
    }
    Some(lines)
}

/// Justifies a paragraph by splitting it on whitespace first.
///
/// # Examples
///
/// ```
/// use algoforge::strings::text_justify::justify_text;
///
/// let lines = justify_text("the quick brown fox", 10).unwrap();
/// assert_eq!(lines, ["the  quick", "brown fox "]);
/// ```
pub fn justify_text(text: &str, width: usize) -> Option<Vec<String>> {
    let words: Vec<&str> = text.split_whitespace().collect();
    text_justify(&words, width)
}

fn render_line<S: AsRef<str>>(words: &[S], width: usize, is_last: bool) -> String {
    let letters: usize = words.iter().map(|w| w.as_ref().chars().count()).sum();
    let mut out = String::with_capacity(width);
    if is_last || words.len() == 1 {
        for (i, w) in words.iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(w.as_ref());
        }
        let used = letters + words.len() - 1;
        out.push_str(&" ".repeat(width - used));
        return out;
    }
    let gaps = words.len() - 1;
    let spaces = width - letters;
    let (base, extra) = (spaces / gaps, spaces % gaps);
    for (i, w) in words.iter().enumerate() {
        out.push_str(w.as_ref());
        if i < gaps {
            out.push_str(&" ".repeat(base + usize::from(i < extra)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn justifies_classic_example() {
        let words = [
            "This",
            "is",
            "an",
            "example",
            "of",
            "text",
            "justification.",
        ];
        let lines = text_justify(&words, 16).unwrap();
        assert_eq!(
            lines,
            ["This    is    an", "example  of text", "justification.  "]
        );
    }

    #[test]
    fn spreads_remainder_to_left_gaps() {
        let lines = text_justify(&["a", "b", "c", "d", "e"], 6).unwrap();
        assert_eq!(lines, ["a  b c", "d e   "]);
    }

    #[test]
    fn single_word_line_is_left_aligned() {
        let lines = text_justify(&["tiny", "enormousword"], 12).unwrap();
        assert_eq!(lines, ["tiny        ", "enormousword"]);
    }

    #[test]
    fn rejects_word_wider_than_width() {
        assert_eq!(text_justify(&["abcdef"], 5), None);
    }

    #[test]
    fn empty_input_gives_no_lines() {
        let none: [&str; 0] = [];
        assert_eq!(text_justify(&none, 10), Some(vec![]));
    }

    #[test]
    fn accepts_owned_strings() {
        let words = vec![String::from("ab"), String::from("cd")];
        assert_eq!(text_justify(&words, 5), Some(vec![String::from("ab cd")]));
    }

    #[test]
    fn justify_text_ignores_extra_whitespace() {
        let lines = justify_text("  the   quick\tbrown ", 9).unwrap();
        assert_eq!(lines, ["the quick", "brown    "]);
    }
}
