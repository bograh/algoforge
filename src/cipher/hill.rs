//! Hill cipher over the 26 uppercase letters.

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
    /// Returns `None` if the key has the wrong length or is not invertible mod 26.
    pub fn new(_size: usize, _key: &[i64]) -> Option<Self> {
        todo!()
    }

    /// Encrypts the ASCII letters of `text`, ignoring other characters.
    pub fn encrypt(&self, _text: &str) -> String {
        todo!()
    }

    /// Decrypts `text`. Returns `None` if it contains non-letters or its length is
    /// not a multiple of the block size.
    pub fn decrypt(&self, _text: &str) -> Option<String> {
        todo!()
    }
}
