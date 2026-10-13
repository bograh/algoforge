use algoforge::cipher::base64::{decode, encode};

fn main() {
    for text in ["", "f", "fo", "foobar", "Rust & Base64!"] {
        let encoded = encode(text.as_bytes());
        let decoded = decode(&encoded).expect("encoder output is valid");
        println!(
            "{text:?} -> {encoded} -> {:?}",
            String::from_utf8_lossy(&decoded)
        );
    }

    println!(
        "wrapped input: {:?}",
        decode("Zm9v\nYmFy").map(|b| String::from_utf8_lossy(&b).into_owned())
    );
    println!("bad input:     {:?}", decode("Zm9v!"));
}
