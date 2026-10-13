use algoforge::cipher::polybius::{decode, decode_keyed, encode, encode_keyed};

fn main() {
    let message = "Meet at the old bridge";
    let digits = encode(message);
    println!("plain grid: {digits}");
    println!(
        "decoded:    {}",
        decode(&digits).expect("encoder output is valid")
    );

    let keyed = encode_keyed(message, "KEY");
    println!("keyed grid: {keyed}");
    println!(
        "decoded:    {}",
        decode_keyed(&keyed, "KEY").expect("encoder output is valid")
    );

    println!("odd digits: {:?}", decode("231"));
}
