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

/// Reverses [`encrypt`] for the same number of rails.
/// Returns `None` if `rails` is zero.
pub fn decrypt(cipher: &str, rails: usize) -> Option<String> {
    if rails == 0 {
        return None;
    }
    if rails == 1 {
        return Some(cipher.to_string());
    }
    let chars: Vec<char> = cipher.chars().collect();
    let n = chars.len();

    // Each rail holds a contiguous slice of the ciphertext, so count the
    // positions per rail and split the ciphertext into those slices.
    let mut counts = vec![0usize; rails];
    for i in 0..n {
        counts[rail_of(i, rails)] += 1;
    }
    let mut rows = Vec::with_capacity(rails);
    let mut start = 0;
    for count in counts {
        rows.push(chars[start..start + count].iter().copied());
        start += count;
    }

    // Walk the zig-zag again, pulling each character from its rail in order.
    (0..n).map(|i| rows[rail_of(i, rails)].next()).collect()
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
        assert_eq!(decrypt("anything", 0), None);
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

    #[test]
    fn decrypts_wikipedia_example() {
        assert_eq!(
            decrypt("WECRLTEERDSOEEFEAOCAIVDEN", 3).as_deref(),
            Some("WEAREDISCOVEREDFLEEATONCE")
        );
    }

    #[test]
    fn decrypt_inverts_encrypt() {
        let text = "Rail fences zig and zag, 1234567890!";
        for rails in 1..=8 {
            let secret = encrypt(text, rails).unwrap();
            assert_eq!(
                decrypt(&secret, rails).as_deref(),
                Some(text),
                "rails {rails}"
            );
        }
    }
}
