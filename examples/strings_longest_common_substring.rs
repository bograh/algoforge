use algoforge::strings::longest_common_substring::{
    longest_common_substring, longest_common_substring_positions,
};

fn main() {
    let a = "the quick brown fox";
    let b = "a quick brown dog";
    let shared = longest_common_substring(a.as_bytes(), b.as_bytes());
    println!("shared run: {:?}", String::from_utf8_lossy(shared));

    let (start_a, start_b, len) = longest_common_substring_positions(a.as_bytes(), b.as_bytes());
    println!("starts at {start_a} in the first and {start_b} in the second, length {len}");
}
