use algoforge::cipher::autokey::{decrypt, encrypt};

fn main() {
    let key = "QUEEN";
    let message = "Attack at dawn, bring the map.";
    let secret = encrypt(message, key).expect("key has letters");
    println!("encrypted: {secret}");
    println!(
        "decrypted: {}",
        decrypt(&secret, key).expect("key has letters")
    );

    // Repeated plaintext letters do not give a repeated key stream.
    println!(
        "AAAA with key B: {}",
        encrypt("AAAA", "B").expect("key has letters")
    );
    println!("empty key: {:?}", encrypt(message, ""));
}
