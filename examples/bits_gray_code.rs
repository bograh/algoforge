use algoforge::bits::gray_code::{gray_decode, gray_encode, gray_sequence};

fn main() {
    println!(
        "3-bit Gray sequence: {:?}",
        gray_sequence(3).unwrap_or_default()
    );
    let position = 5;
    let code = gray_encode(position);
    println!(
        "position {position} -> code {code:03b} -> back to {}",
        gray_decode(code)
    );
}
