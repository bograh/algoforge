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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_wikipedia_example() {
        assert_eq!(
            encrypt("WEAREDISCOVEREDFLEEATONCE", 3).as_deref(),
            Some("WECRLTEERDSOEEFEAOCAIVDEN")
        );
    }

    #[test]
    fn two_rails_alternates_characters() {
        assert_eq!(encrypt("ABCDEF", 2).as_deref(), Some("ACEBDF"));
    }

    #[test]
    fn one_rail_is_identity() {
        assert_eq!(encrypt("unchanged", 1).as_deref(), Some("unchanged"));
    }

    #[test]
    fn zero_rails_is_rejected() {
        assert_eq!(encrypt("anything", 0), None);
    }

    #[test]
    fn more_rails_than_characters() {
        assert_eq!(encrypt("AB", 5).as_deref(), Some("AB"));
        assert_eq!(encrypt("", 4).as_deref(), Some(""));
    }

    #[test]
    fn handles_multibyte_characters_as_units() {
        assert_eq!(encrypt("héllo", 2).as_deref(), Some("hloél"));
    }
}
