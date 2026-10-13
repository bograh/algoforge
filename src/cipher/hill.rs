//! Hill cipher over the 26 uppercase letters.
//!
//! Plaintext letters become numbers 0 to 25. The text is split into blocks of
//! `size` letters, and each block `v` is encrypted as `K v mod 26` for a key
//! matrix `K`. Decryption multiplies by the inverse of `K` modulo 26, which
//! exists exactly when `det(K)` is coprime to 26. The inverse is computed from
//! the adjugate (cofactor transpose) scaled by `det(K)^-1`. Keys are reduced
//! modulo 26 when the cipher is built, so large or negative entries cannot
//! overflow the intermediate sums.
//!
//! - Key setup: O(size!) for the cofactor expansion, fine for small blocks
//! - Encrypt or decrypt: O(n * size) for a text of n letters
//! - Space: O(size^2) for the key and its inverse

/// Modulus for the alphabet A-Z.
const MODULUS: i64 = 26;

/// Letter index used to pad the last block (`X`).
const PAD: i64 = 23;

/// A Hill cipher with an invertible `size x size` key matrix over Z/26.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hill {
    size: usize,
    key: Vec<Vec<i64>>,
    inverse: Vec<Vec<i64>>,
}

impl Hill {
    /// Builds a cipher from a row-major `size x size` key.
    ///
    /// Entries are reduced modulo 26 first, so negative or very large values
    /// behave like their residues. Returns `None` if the key has the wrong length
    /// or is not invertible mod 26.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::cipher::hill::Hill;
    ///
    /// let cipher = Hill::new(2, &[3, 3, 2, 5]).unwrap();
    /// assert_eq!(cipher.encrypt("HELP"), "HIAT");
    /// assert_eq!(cipher.decrypt("HIAT").as_deref(), Some("HELP"));
    /// ```
    pub fn new(size: usize, key: &[i64]) -> Option<Self> {
        if size == 0 || key.len() != size * size {
            return None;
        }
        let matrix: Vec<Vec<i64>> = key
            .chunks(size)
            .map(|row| {
                row.iter()
                    .map(|v| v.rem_euclid(MODULUS))
                    .collect::<Vec<i64>>()
            })
            .collect();
        let det_inv = mod_inverse(determinant(&matrix).rem_euclid(MODULUS))?;
        let inverse: Vec<Vec<i64>> = (0..size)
            .map(|i| {
                (0..size)
                    .map(|j| (cofactor(&matrix, j, i) * det_inv).rem_euclid(MODULUS))
                    .collect::<Vec<i64>>()
            })
            .collect();
        Some(Self {
            size,
            key: matrix,
            inverse,
        })
    }

    /// Encrypts the ASCII letters of `text`, ignoring other characters.
    ///
    /// The letters are uppercased and padded with `X` to a whole number of blocks.
    pub fn encrypt(&self, text: &str) -> String {
        let mut values: Vec<i64> = text
            .bytes()
            .filter(u8::is_ascii_alphabetic)
            .map(letter_value)
            .collect();
        while values.len() % self.size != 0 {
            values.push(PAD);
        }
        values
            .chunks(self.size)
            .flat_map(|block| multiply(&self.key, block))
            .map(to_letter)
            .collect()
    }

    /// Decrypts `text`. Returns `None` if it contains non-letters or its length is
    /// not a multiple of the block size.
    pub fn decrypt(&self, text: &str) -> Option<String> {
        if !text.bytes().all(|b| b.is_ascii_alphabetic()) || text.len() % self.size != 0 {
            return None;
        }
        let values: Vec<i64> = text.bytes().map(letter_value).collect();
        Some(
            values
                .chunks(self.size)
                .flat_map(|block| multiply(&self.inverse, block))
                .map(to_letter)
                .collect(),
        )
    }
}

/// Index of an ASCII letter in the alphabet, with A = 0.
fn letter_value(b: u8) -> i64 {
    i64::from(b.to_ascii_uppercase() - b'A')
}

fn to_letter(value: i64) -> char {
    char::from(b'A' + value as u8)
}

/// Computes `matrix * block` modulo 26.
fn multiply(matrix: &[Vec<i64>], block: &[i64]) -> Vec<i64> {
    matrix
        .iter()
        .map(|row| {
            let dot: i64 = row.iter().zip(block).map(|(m, v)| m * v).sum();
            dot.rem_euclid(MODULUS)
        })
        .collect()
}

/// Inverse of `value` modulo 26, if one exists.
fn mod_inverse(value: i64) -> Option<i64> {
    (1..MODULUS).find(|&x| value * x % MODULUS == 1)
}

/// Determinant of a square integer matrix, by cofactor expansion along row 0.
fn determinant(m: &[Vec<i64>]) -> i64 {
    match m {
        [] => 1,
        [row] => row[0],
        _ => (0..m.len())
            .map(|col| m[0][col] * cofactor(m, 0, col))
            .sum(),
    }
}

/// Signed determinant of the minor obtained by removing `row` and `col`.
fn cofactor(m: &[Vec<i64>], row: usize, col: usize) -> i64 {
    let sign = if (row + col) % 2 == 0 { 1 } else { -1 };
    sign * determinant(&minor(m, row, col))
}

/// The matrix with `row` and `col` removed.
fn minor(m: &[Vec<i64>], row: usize, col: usize) -> Vec<Vec<i64>> {
    m.iter()
        .enumerate()
        .filter(|&(r, _)| r != row)
        .map(|(_, line)| {
            let kept: Vec<i64> = line
                .iter()
                .enumerate()
                .filter(|&(c, _)| c != col)
                .map(|(_, &v)| v)
                .collect();
            kept
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_3x3_example() {
        let cipher = Hill::new(3, &[6, 24, 1, 13, 16, 10, 20, 17, 15]).unwrap();
        assert_eq!(cipher.encrypt("ACT"), "POH");
        assert_eq!(cipher.decrypt("POH").as_deref(), Some("ACT"));
    }

    #[test]
    fn two_by_two_example() {
        let cipher = Hill::new(2, &[3, 3, 2, 5]).unwrap();
        assert_eq!(cipher.encrypt("HELP"), "HIAT");
        assert_eq!(cipher.decrypt("HIAT").as_deref(), Some("HELP"));
    }

    #[test]
    fn encrypt_ignores_non_letters_and_case() {
        let cipher = Hill::new(2, &[3, 3, 2, 5]).unwrap();
        assert_eq!(cipher.encrypt("he lp!"), "HIAT");
    }

    #[test]
    fn short_text_is_padded_to_a_full_block() {
        let cipher = Hill::new(3, &[6, 24, 1, 13, 16, 10, 20, 17, 15]).unwrap();
        let encrypted = cipher.encrypt("HELLO");
        assert_eq!(cipher.decrypt(&encrypted).as_deref(), Some("HELLOX"));
    }

    #[test]
    fn non_invertible_keys_are_rejected() {
        assert!(Hill::new(2, &[2, 4, 1, 2]).is_none());
        assert!(Hill::new(2, &[2, 0, 0, 1]).is_none());
        assert!(Hill::new(2, &[1, 2, 3]).is_none());
    }

    #[test]
    fn decrypt_rejects_bad_input() {
        let cipher = Hill::new(2, &[3, 3, 2, 5]).unwrap();
        assert_eq!(cipher.decrypt("HIA"), None);
        assert_eq!(cipher.decrypt("HI1A"), None);
    }

    #[test]
    fn negative_and_huge_key_entries_match_their_residues() {
        let plain = Hill::new(2, &[3, 3, 2, 5]).unwrap();
        let negative = Hill::new(2, &[-23, 3, 2, 5]).unwrap();
        let huge = 26 * 10_i64.pow(17);
        let large = Hill::new(2, &[3 + huge, 3, 2, 5 + huge]).unwrap();
        assert_eq!(negative.encrypt("HELP"), plain.encrypt("HELP"));
        assert_eq!(large.encrypt("HELP"), "HIAT");
    }
}
