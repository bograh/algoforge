//! Playfair digraph cipher.

const SIZE: usize = 5;

/// Encrypts letters in pairs using a 5x5 square built from `key`.
/// `J` is folded into `I`, and non-letters are ignored.
pub fn encrypt(text: &str, key: &str) -> String {
    let square = key_square(key);
    let letters: Vec<char> = text.chars().filter_map(normalize).collect();
    let mut out = String::with_capacity(letters.len() + 1);
    let mut i = 0;
    while i < letters.len() {
        let a = letters[i];
        // A repeated letter starts a new pair padded with X; an odd tail gets an X too.
        let (b, step) = match letters.get(i + 1) {
            Some(&b) if b != a => (b, 2),
            _ => ('X', 1),
        };
        let (x, y) = encrypt_pair(&square, a, b);
        out.push(x);
        out.push(y);
        i += step;
    }
    out
}

/// Uppercases an ASCII letter and maps `J` to `I`. Other characters give `None`.
fn normalize(c: char) -> Option<char> {
    match c.to_ascii_uppercase() {
        'J' => Some('I'),
        u @ 'A'..='Z' => Some(u),
        _ => None,
    }
}

/// The 25 letters of the alphabet without `J`, starting with the key's letters.
fn key_square(key: &str) -> Vec<char> {
    let mut square = Vec::with_capacity(SIZE * SIZE);
    for c in key.chars().chain('A'..='Z').filter_map(normalize) {
        if !square.contains(&c) {
            square.push(c);
        }
    }
    square
}

fn position(square: &[char], c: char) -> (usize, usize) {
    let idx = square
        .iter()
        .position(|&s| s == c)
        .expect("normalized letters are always in the square");
    (idx / SIZE, idx % SIZE)
}

fn encrypt_pair(square: &[char], a: char, b: char) -> (char, char) {
    let (ra, ca) = position(square, a);
    let (rb, cb) = position(square, b);
    if ra == rb {
        (
            square[ra * SIZE + (ca + 1) % SIZE],
            square[rb * SIZE + (cb + 1) % SIZE],
        )
    } else if ca == cb {
        (
            square[((ra + 1) % SIZE) * SIZE + ca],
            square[((rb + 1) % SIZE) * SIZE + cb],
        )
    } else {
        (square[ra * SIZE + cb], square[rb * SIZE + ca])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_wikipedia_example() {
        assert_eq!(
            encrypt("Hide the gold in the tree stump", "PLAYFAIR EXAMPLE"),
            "BMODZBXDNABEKUDMUIXMMOUVIF"
        );
    }

    #[test]
    fn splits_doubled_letters_and_pads_odd_length() {
        assert_eq!(encrypt("HELLO", ""), "KCNVMP");
        assert_eq!(encrypt("instruments", "MONARCHY"), "GATLMZCLRQXA");
    }

    #[test]
    fn folds_j_into_i() {
        assert_eq!(encrypt("JOIN", "KEY"), encrypt("IOIN", "KEY"));
    }

    #[test]
    fn ignores_case_and_non_letters() {
        assert_eq!(encrypt("hi there!", "key"), encrypt("HITHERE", "KEY"));
    }

    #[test]
    fn empty_text_gives_empty_output() {
        assert_eq!(encrypt("", "KEY"), "");
        assert_eq!(encrypt("123 !?", "KEY"), "");
    }

    #[test]
    fn repeated_key_letters_do_not_change_the_square() {
        assert_eq!(encrypt("ABCD", "AAAA"), encrypt("ABCD", "A"));
    }
}
