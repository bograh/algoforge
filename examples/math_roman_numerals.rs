use algoforge::math::roman_numerals::{from_roman, to_roman};

fn main() {
    for n in [4u32, 14, 1994, 3999] {
        println!("{n} -> {}", to_roman(n).unwrap_or_default());
    }
    for s in ["MCMXCIV", "XLII", "IIII"] {
        println!("{s} -> {:?}", from_roman(s));
    }
}
