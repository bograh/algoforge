//! International Morse code for letters and digits.
//!
//! Morse code, devised in the 1830s for the electric telegraph, represents each
//! character as a sequence of short signals (dots) and long signals (dashes).
//! Letters are separated by a single space and words by a slash surrounded by
//! spaces, so the output stays readable as text. The table below is the
//! International (ITU) form covering A to Z and 0 to 9.
//!
//! [`encode`] refuses any character without a Morse form and returns `None`,
//! so a message is never silently altered. [`encode_lossy`] is the alternative
//! for free text: it skips unsupported characters and drops words that become
//! empty. [`decode`] reads the same format back and returns `None` for any
//! token that is not in the table. Lookups ignore case when encoding, and
//! decoding always produces uppercase.
//!
//! The lookup is a linear scan over 36 entries, which keeps the table easy to
//! audit. Each character costs a constant amount of work.
//!
//! - Time: O(n) for encoding and decoding, given the fixed table size
//! - Space: O(n) for the output

const TABLE: [(char, &str); 36] = [
    ('A', ".-"),
    ('B', "-..."),
    ('C', "-.-."),
    ('D', "-.."),
    ('E', "."),
    ('F', "..-."),
    ('G', "--."),
    ('H', "...."),
    ('I', ".."),
    ('J', ".---"),
    ('K', "-.-"),
    ('L', ".-.."),
    ('M', "--"),
    ('N', "-."),
    ('O', "---"),
    ('P', ".--."),
    ('Q', "--.-"),
    ('R', ".-."),
    ('S', "..."),
    ('T', "-"),
    ('U', "..-"),
    ('V', "...-"),
    ('W', ".--"),
    ('X', "-..-"),
    ('Y', "-.--"),
    ('Z', "--.."),
    ('0', "-----"),
    ('1', ".----"),
    ('2', "..---"),
    ('3', "...--"),
    ('4', "....-"),
    ('5', "....."),
    ('6', "-...."),
    ('7', "--..."),
    ('8', "---.."),
    ('9', "----."),
];

/// Encodes letters and digits, separating letters with spaces and words with ` / `.
/// Returns `None` if a character has no Morse form.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::morse::encode;
///
/// assert_eq!(encode("SOS").as_deref(), Some("... --- ..."));
/// ```
pub fn encode(text: &str) -> Option<String> {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        let codes: Option<Vec<&str>> = word.chars().map(lookup_char).collect();
        words.push(codes?.join(" "));
    }
    Some(words.join(" / "))
}

/// Decodes Morse produced by [`encode`]. Returns `None` for unknown codes.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::morse::decode;
///
/// assert_eq!(decode(".... . .-.. .-.. --- / .-- --- .-. .-.. -..").as_deref(), Some("HELLO WORLD"));
/// ```
pub fn decode(code: &str) -> Option<String> {
    if code.is_empty() {
        return Some(String::new());
    }
    let mut out = String::new();
    for (i, word) in code.split(" / ").enumerate() {
        if i > 0 {
            out.push(' ');
        }
        for token in word.split(' ') {
            out.push(lookup_code(token)?);
        }
    }
    Some(out)
}

/// Morse code for one character, ignoring case.
fn lookup_char(c: char) -> Option<&'static str> {
    let c = c.to_ascii_uppercase();
    TABLE.iter().find(|(k, _)| *k == c).map(|(_, code)| *code)
}

/// Character for one Morse code, or `None` if the code is unknown.
fn lookup_code(token: &str) -> Option<char> {
    TABLE
        .iter()
        .find(|(_, code)| *code == token)
        .map(|(c, _)| *c)
}

/// Like [`encode`], but skips characters without a Morse form and drops words
/// that end up empty.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::morse::encode_lossy;
///
/// assert_eq!(encode_lossy("hi! ok"), ".... .. / --- -.-");
/// ```
pub fn encode_lossy(text: &str) -> String {
    let words: Vec<String> = text
        .split_whitespace()
        .map(|word| {
            word.chars()
                .filter_map(lookup_char)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|codes| !codes.is_empty())
        .collect();
    words.join(" / ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_sos() {
        assert_eq!(encode("SOS").as_deref(), Some("... --- ..."));
    }

    #[test]
    fn separates_words_with_slashes() {
        assert_eq!(
            encode("hello world").as_deref(),
            Some(".... . .-.. .-.. --- / .-- --- .-. .-.. -..")
        );
    }

    #[test]
    fn encodes_digits() {
        assert_eq!(encode("a1").as_deref(), Some(".- .----"));
        assert_eq!(encode("0").as_deref(), Some("-----"));
    }

    #[test]
    fn rejects_characters_without_morse_form() {
        assert_eq!(encode("hi!"), None);
    }

    #[test]
    fn decodes_words_and_digits() {
        assert_eq!(decode("... --- ...").as_deref(), Some("SOS"));
        assert_eq!(decode(".- .----").as_deref(), Some("A1"));
        assert_eq!(
            decode(".... . .-.. .-.. --- / .-- --- .-. .-.. -..").as_deref(),
            Some("HELLO WORLD")
        );
    }

    #[test]
    fn rejects_unknown_codes() {
        assert_eq!(decode("........"), None);
        assert_eq!(decode("... ?"), None);
    }

    #[test]
    fn empty_input_round_trips() {
        assert_eq!(encode(""), Some(String::new()));
        assert_eq!(decode(""), Some(String::new()));
    }

    #[test]
    fn round_trips_uppercase_text() {
        let text = "THE QUICK BROWN FOX 2026";
        assert_eq!(decode(&encode(text).unwrap()).as_deref(), Some(text));
    }

    #[test]
    fn lossy_encoding_skips_unknown_characters() {
        assert_eq!(encode_lossy("hi!"), ".... ..");
        assert_eq!(encode_lossy("?? ok"), "--- -.-");
        assert_eq!(encode_lossy("!!! ?"), "");
    }
}
