use algoforge::strings::polynomial_hash::PolynomialHash;

fn main() {
    let text = b"banana";
    let h = PolynomialHash::new(text, 131, 1_000_000_007).expect("valid parameters");

    println!("hash of \"an\" at 1..3: {:?}", h.substring_hash(1, 3));
    println!("hash of \"an\" at 3..5: {:?}", h.substring_hash(3, 5));
    println!(
        "\"an\" equals \"an\": {:?}",
        h.substrings_equal((1, 3), (3, 5))
    );
    println!(
        "\"ba\" equals \"na\": {:?}",
        h.substrings_equal((0, 2), (2, 4))
    );
    println!("out-of-range query: {:?}", h.substring_hash(4, 9));
}
