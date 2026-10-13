//! Regular expression matching with `.` and `*`.

/// Errors reported for malformed patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegexError {
    /// A `*` has no preceding character to repeat, or follows another `*`.
    DanglingStar,
}

/// One pattern element: a literal character or `.` (`None`), optionally starred.
#[derive(Clone, Copy)]
struct Atom {
    ch: Option<char>,
    star: bool,
}

impl Atom {
    fn matches(self, c: char) -> bool {
        match self.ch {
            None => true,
            Some(expected) => expected == c,
        }
    }
}

/// Returns whether the whole `text` matches `pattern`.
///
/// `.` matches any single character and `x*` matches zero or more copies of
/// the character `x`. Every other character matches itself.
pub fn regex_match(pattern: &str, text: &str) -> Result<bool, RegexError> {
    let atoms = parse(pattern)?;
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();

    // reach[j]: the atoms processed so far can match exactly chars[..j].
    let mut reach = vec![false; n + 1];
    reach[0] = true;
    for atom in atoms {
        let mut next = vec![false; n + 1];
        if atom.star {
            // Zero copies keep every current position; more copies extend them.
            next.copy_from_slice(&reach);
        }
        for (j, &c) in chars.iter().enumerate() {
            let can_consume = if atom.star { next[j] } else { reach[j] };
            if can_consume && atom.matches(c) {
                next[j + 1] = true;
            }
        }
        reach = next;
    }
    Ok(reach[n])
}

fn parse(pattern: &str) -> Result<Vec<Atom>, RegexError> {
    let mut atoms: Vec<Atom> = Vec::new();
    for c in pattern.chars() {
        if c == '*' {
            match atoms.last_mut() {
                Some(last) if !last.star => last.star = true,
                _ => return Err(RegexError::DanglingStar),
            }
        } else {
            let ch = if c == '.' { None } else { Some(c) };
            atoms.push(Atom { ch, star: false });
        }
    }
    Ok(atoms)
}
