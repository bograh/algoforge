//! Bacon's cipher: letters as five-symbol groups of A and B.

/// Writes each letter as its five-bit index, using `A` for 0 and `B` for 1.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 5);
    for c in text.chars() {
        if let Some(index) = letter_index(c) {
            for bit in (0..5).rev() {
                out.push(if (index >> bit) & 1 == 0 { 'A' } else { 'B' });
            }
        }
    }
    out
}

/// Reverses [`encode`]. Returns `None` for a length that is not a multiple of five,
/// for symbols other than `A` and `B`, or for a group above `Z`.
pub fn decode(code: &str) -> Option<String> {
    let bytes = code.as_bytes();
    if bytes.len() % 5 != 0 {
        return None;
    }
    bytes
        .chunks_exact(5)
        .map(|group| {
            let mut index = 0u8;
            for &b in group {
                let bit = match b {
                    b'A' => 0,
                    b'B' => 1,
                    _ => return None,
                };
                index = (index << 1) | bit;
            }
            (index < 26).then(|| char::from(b'A' + index))
        })
        .collect()
}

/// Position (0 to 25) of an ASCII letter, ignoring case.
fn letter_index(c: char) -> Option<u8> {
    match c.to_ascii_uppercase() {
        u @ 'A'..='Z' => Some(u as u8 - b'A'),
        _ => None,
    }
}
