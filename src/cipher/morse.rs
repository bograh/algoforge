//! International Morse code for letters and digits.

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
pub fn encode(text: &str) -> Option<String> {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        let codes: Option<Vec<&str>> = word.chars().map(lookup_char).collect();
        words.push(codes?.join(" "));
    }
    Some(words.join(" / "))
}

/// Decodes Morse produced by [`encode`]. Returns `None` for unknown codes.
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
