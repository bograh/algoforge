//! Rail fence (zig-zag) transposition cipher.

/// Writes `text` in a zig-zag over `rails` rows and reads the rows top to bottom.
/// Returns `None` if `rails` is zero.
pub fn encrypt(text: &str, rails: usize) -> Option<String> {
    if rails == 0 {
        return None;
    }
    if rails == 1 {
        return Some(text.to_string());
    }
    let mut fences = vec![String::new(); rails];
    for (i, c) in text.chars().enumerate() {
        fences[rail_of(i, rails)].push(c);
    }
    Some(fences.concat())
}

/// Row that character `i` lands on when zig-zagging over `rails` rows (`rails >= 2`).
fn rail_of(i: usize, rails: usize) -> usize {
    let period = 2 * (rails - 1);
    let phase = i % period;
    phase.min(period - phase)
}
