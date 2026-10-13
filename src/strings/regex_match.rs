//! Regular expression matching with `.` and `*`.

/// Errors reported for malformed patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegexError {
    /// A `*` has no preceding character to repeat, or follows another `*`.
    DanglingStar,
}

/// Returns whether the whole `text` matches `pattern`.
///
/// `.` matches any single character and `x*` matches zero or more copies of
/// the character `x`. Every other character matches itself.
pub fn regex_match(_pattern: &str, _text: &str) -> Result<bool, RegexError> {
    todo!()
}
