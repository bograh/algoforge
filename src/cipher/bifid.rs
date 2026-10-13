//! Bifid cipher.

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
pub fn encrypt(text: &str, key: &str) -> String {
    let square = Square::new(key);
    let plain: Vec<u8> = text.bytes().filter_map(normalize).collect();
    let coords: Vec<(usize, usize)> = plain.iter().map(|&b| square.coords(b)).collect();
    // Row coordinates followed by column coordinates, read as one stream.
    let stream: Vec<usize> = coords
        .iter()
        .map(|&(row, _)| row)
        .chain(coords.iter().map(|&(_, col)| col))
        .collect();
    stream
        .chunks_exact(2)
        .map(|p| square.letter(p[0], p[1]))
        .collect()
}

/// Decrypts `text` produced by [`encrypt`] with the same `key`.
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
