//! Luhn (mod 10) checksum validation.

/// Returns `true` if `number` passes the Luhn check.
///
/// Spaces and dashes are ignored. Any other non-digit character, or an empty
/// number, makes the input invalid.
pub fn is_valid(number: &str) -> bool {
    let mut digits = Vec::new();
    for c in number.chars().filter(|&c| c != ' ' && c != '-') {
        match c.to_digit(10) {
            Some(d) => digits.push(d),
            None => return false,
        }
    }
    if digits.is_empty() {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| if i % 2 == 1 { doubled(d) } else { d })
        .sum();
    sum % 10 == 0
}

/// Doubles a digit and folds the result back into one digit (for example 9
/// becomes 9, because 18 - 9 = 9).
fn doubled(d: u32) -> u32 {
    let x = d * 2;
    if x > 9 {
        x - 9
    } else {
        x
    }
}
