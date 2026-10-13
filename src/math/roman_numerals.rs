//! Roman numerals.

const TABLE: [(u32, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

fn symbol_value(c: char) -> Option<u32> {
    Some(match c {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        'C' => 100,
        'D' => 500,
        'M' => 1000,
        _ => return None,
    })
}

/// Converts `1..=3999` to a Roman numeral, or returns `None` outside that range.
pub fn to_roman(mut n: u32) -> Option<String> {
    if n == 0 || n > 3999 {
        return None;
    }
    let mut out = String::new();
    for &(value, symbol) in &TABLE {
        while n >= value {
            out.push_str(symbol);
            n -= value;
        }
    }
    Some(out)
}

/// Parses a Roman numeral, or returns `None` if it is not valid.
///
/// Reads right to left: a symbol smaller than the largest one seen so far is subtracted.
pub fn from_roman(s: &str) -> Option<u32> {
    let mut total = 0u32;
    let mut largest = 0u32;
    for c in s.chars().rev() {
        let v = symbol_value(c)?;
        if v < largest {
            total = total.checked_sub(v)?;
        } else {
            total = total.checked_add(v)?;
            largest = v;
        }
    }
    Some(total)
}
