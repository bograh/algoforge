use algoforge::cipher::base32::{decode, encode};

fn main() {
    let secret = b"Hello!\xde\xad\xbe\xef";
    let encoded = encode(secret);
    println!("encoded: {encoded}");
    let decoded = decode(&encoded).expect("encoder output is valid");
    println!("round trip ok: {}", decoded == secret);

    println!(
        "lowercase: {:?}",
        decode("mzxw6ytboi======").map(|b| String::from_utf8_lossy(&b).into_owned())
    );
    println!("bad length: {:?}", decode("MZXW6"));
}
