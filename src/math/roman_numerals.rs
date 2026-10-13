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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_conversions() {
        assert_eq!(to_roman(1).as_deref(), Some("I"));
        assert_eq!(to_roman(4).as_deref(), Some("IV"));
        assert_eq!(to_roman(14).as_deref(), Some("XIV"));
        assert_eq!(to_roman(1994).as_deref(), Some("MCMXCIV"));
        assert_eq!(to_roman(3999).as_deref(), Some("MMMCMXCIX"));
    }

    #[test]
    fn out_of_range_is_rejected() {
        assert_eq!(to_roman(0), None);
        assert_eq!(to_roman(4000), None);
    }

    #[test]
    fn parses_known_numerals() {
        assert_eq!(from_roman("MCMXCIV"), Some(1994));
        assert_eq!(from_roman("XIV"), Some(14));
    }

    #[test]
    fn round_trip_for_every_value() {
        for n in 1..=3999 {
            let s = to_roman(n).unwrap();
            assert_eq!(from_roman(&s), Some(n), "round trip failed for {s}");
        }
    }
}
