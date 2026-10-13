//! Bifid cipher.
//!
//! Letters are placed in a 5x5 Polybius square built from a keyword, with `J`
//! folded into `I`. The row and column of each letter are written out as two
//! rows of numbers, then read back off in pairs to produce the ciphertext. Because
//! each output letter depends on coordinates from across the message, the cipher
//! spreads information between neighbouring letters, which a plain substitution
//! cannot do.
//!
//! - Time: O(n) for a message of n letters, plus O(1) to build the square
//! - Space: O(n) for the coordinate stream
//! - Round trip: `decrypt(encrypt(m, k), k)` equals `m` with non-letters removed
//!   and `J` replaced by `I`

const SIZE: usize = 5;

/// Maps a byte to an upper-case letter with `J` folded into `I`, or `None` for other bytes.
fn normalize(b: u8) -> Option<u8> {
    match b.to_ascii_uppercase() {
        b'J' => Some(b'I'),
        upper @ b'A'..=b'Z' => Some(upper),
        _ => None,
    }
}

/// A 5x5 Polybius square built from a key, with a lookup from letter to position.
struct Square {
    cells: [[u8; SIZE]; SIZE],
    pos: [(usize, usize); 26],
}

impl Square {
    fn new(key: &str) -> Self {
        let mut cells = [[0u8; SIZE]; SIZE];
        let mut pos = [(0, 0); 26];
        let mut seen = [false; 26];
        let mut count = 0;
        for b in key.bytes().chain(b'A'..=b'Z').filter_map(normalize) {
            let idx = usize::from(b - b'A');
            if !seen[idx] {
                seen[idx] = true;
                let (row, col) = (count / SIZE, count % SIZE);
                cells[row][col] = b;
                pos[idx] = (row, col);
                count += 1;
            }
        }
        Square { cells, pos }
    }

    fn coords(&self, b: u8) -> (usize, usize) {
        self.pos[usize::from(b - b'A')]
    }

    fn letter(&self, row: usize, col: usize) -> char {
        char::from(self.cells[row][col])
    }
}

/// Encrypts `text` with the Bifid cipher over a 5x5 Polybius square built from `key`.
///
/// Letters are upper-cased, `J` is folded into `I`, and other characters are dropped.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::bifid::encrypt;
///
/// assert_eq!(encrypt("ABC", ""), "AAH");
/// ```
pub fn encrypt(text: &str, key: &str) -> String {
    let square = Square::new(key);
    let plain: Vec<u8> = text.bytes().filter_map(normalize).collect();
    let n = plain.len();
    // Row coordinates followed by column coordinates, written in place.
    let mut stream = vec![0; 2 * n];
    for (i, &b) in plain.iter().enumerate() {
        let (row, col) = square.coords(b);
        stream[i] = row;
        stream[n + i] = col;
    }
    stream
        .chunks_exact(2)
        .map(|p| square.letter(p[0], p[1]))
        .collect()
}

/// Decrypts `text` produced by [`encrypt`] with the same `key`.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::bifid::decrypt;
///
/// assert_eq!(decrypt("AAH", ""), "ABC");
/// ```
pub fn decrypt(text: &str, key: &str) -> String {
    let square = Square::new(key);
    let cipher: Vec<u8> = text.bytes().filter_map(normalize).collect();
    // Flattening the cipher coordinates in order restores rows followed by columns.
    let stream: Vec<usize> = cipher
        .iter()
        .flat_map(|&b| {
            let (row, col) = square.coords(b);
            [row, col]
        })
        .collect();
    let (rows, cols) = stream.split_at(cipher.len());
    rows.iter()
        .zip(cols)
        .map(|(&r, &c)| square.letter(r, c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_gives_empty_output() {
        assert_eq!(encrypt("", "KEY"), "");
        assert_eq!(decrypt("", "KEY"), "");
    }

    #[test]
    fn matches_hand_worked_example() {
        // In the default square, "ABC" has rows [0, 0, 0] and columns [0, 1, 2].
        assert_eq!(encrypt("ABC", ""), "AAH");
        assert_eq!(decrypt("AAH", ""), "ABC");
    }

    #[test]
    fn round_trips_with_keyword() {
        let cipher = encrypt("ATTACK AT DAWN", "CIPHER");
        assert_eq!(cipher.len(), 12);
        assert_eq!(decrypt(&cipher, "CIPHER"), "ATTACKATDAWN");
    }

    #[test]
    fn folds_j_into_i() {
        assert_eq!(encrypt("J", ""), "I");
        assert_eq!(decrypt("I", ""), "I");
    }

    #[test]
    fn ignores_non_letters_and_case() {
        assert_eq!(encrypt("a-t t!", ""), encrypt("ATT", ""));
    }
}
