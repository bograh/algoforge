//! Playfair digraph cipher.
//!
//! The Playfair cipher was invented in 1854 and encrypts letters two at a
//! time, so single-letter frequency analysis does not apply directly. The key
//! fills a 5x5 square, starting with the key's letters with repeats dropped,
//! followed by the rest of the alphabet. `J` shares a square cell with `I`,
//! so the square holds 25 letters.
//!
//! Each pair of letters `a b` is encrypted by where the two sit in the square:
//!
//! - In the same row, each letter is replaced by the one to its right, wrapping
//!   at the edge.
//! - In the same column, each letter is replaced by the one below it, wrapping.
//! - Otherwise the pair forms the corners of a rectangle, and each letter is
//!   replaced by the corner in its own row and the other letter's column.
//!
//! The text is prepared first. Case is ignored, and non-letters are dropped.
//! `J` becomes `I`. A letter repeated inside a pair is split with an `X`, which
//! also covers the case where the plaintext ends on an odd letter. Decryption
//! reverses the moves, so the output keeps the padding `X`s. Those cannot be
//! told apart from real `X`s, so the caller must remove them if needed.
//!
//! - Time: O(n) for a text of length n, with a constant-size square
//! - Space: O(n) for the output

const SIZE: usize = 5;

/// Encrypts letters in pairs using a 5x5 square built from `key`.
///
/// `J` is folded into `I`, case is ignored and non-letters are dropped.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::playfair::encrypt;
///
/// assert_eq!(
///     encrypt("Hide the gold in the tree stump", "PLAYFAIR EXAMPLE"),
///     "BMODZBXDNABEKUDMUIXMMOUVIF"
/// );
/// ```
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
        let (x, y) = map_pair(&square, a, b, 1);
        out.push(x);
        out.push(y);
        i += step;
    }
    out
}

/// Reverses [`encrypt`] for the same key.
///
/// Padding `X`s are not removed, so the output can end with an extra `X` or
/// contain one where a doubled letter was split.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::playfair::decrypt;
///
/// assert_eq!(
///     decrypt("BMODZBXDNABEKUDMUIXMMOUVIF", "PLAYFAIR EXAMPLE"),
///     "HIDETHEGOLDINTHETREXESTUMP"
/// );
/// ```
pub fn decrypt(cipher: &str, key: &str) -> String {
    let square = key_square(key);
    let letters: Vec<char> = cipher.chars().filter_map(normalize).collect();
    let mut out = String::with_capacity(letters.len());
    for pair in letters.chunks(2) {
        match *pair {
            [a, b] => {
                let (x, y) = map_pair(&square, a, b, SIZE - 1);
                out.push(x);
                out.push(y);
            }
            [a] => out.push(a),
            _ => {}
        }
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

/// Maps a digraph. `step` is 1 to encrypt (move right or down) and `SIZE - 1`
/// to decrypt (move left or up), which is the same as moving by -1 mod `SIZE`.
fn map_pair(square: &[char], a: char, b: char, step: usize) -> (char, char) {
    let (ra, ca) = position(square, a);
    let (rb, cb) = position(square, b);
    if ra == rb {
        (
            square[ra * SIZE + (ca + step) % SIZE],
            square[rb * SIZE + (cb + step) % SIZE],
        )
    } else if ca == cb {
        (
            square[((ra + step) % SIZE) * SIZE + ca],
            square[((rb + step) % SIZE) * SIZE + cb],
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

    #[test]
    fn decrypts_wikipedia_example() {
        assert_eq!(
            decrypt("BMODZBXDNABEKUDMUIXMMOUVIF", "PLAYFAIR EXAMPLE"),
            "HIDETHEGOLDINTHETREXESTUMP"
        );
    }

    #[test]
    fn decrypt_recovers_padded_plaintext() {
        assert_eq!(decrypt("GATLMZCLRQXA", "MONARCHY"), "INSTRUMENTSX");
        assert_eq!(
            decrypt(&encrypt("balloon", "KEYWORD"), "KEYWORD"),
            "BALXLOON"
        );
    }

    #[test]
    fn decrypt_keeps_odd_trailing_letter() {
        assert_eq!(decrypt("ABC", ""), decrypt("AB", "") + "C");
    }
}
