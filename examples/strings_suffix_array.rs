use algoforge::strings::suffix_array::{inverse_suffix_array, suffix_array};

fn main() {
    let text = "banana";
    let sa = suffix_array(text.as_bytes());
    println!("suffix array of {text}: {sa:?}");

    for &start in &sa {
        println!("  {:>2}  {}", start, &text[start..]);
    }

    let rank = inverse_suffix_array(&sa);
    println!("suffix starting at 2 sorts at position {}", rank[2]);
}
