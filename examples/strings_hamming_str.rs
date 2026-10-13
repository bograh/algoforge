use algoforge::strings::hamming_str::{distance, mismatch_positions};

fn main() {
    let pairs = [
        ("karolin", "kathrin"),
        ("1011101", "1001001"),
        ("héllo", "hallo"),
    ];
    for (a, b) in pairs {
        println!("{a} vs {b}: distance {:?}", distance(a, b));
        println!("  differing indices: {:?}", mismatch_positions(a, b));
    }
    println!("abc vs ab: {:?}", distance("abc", "ab"));
}
