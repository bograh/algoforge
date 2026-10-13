use algoforge::cipher::vigenere::{decrypt, encrypt};

fn main() {
    let key = "LEMON";
    let message = "Attack at dawn, from the north ridge!";
    let secret = encrypt(message, key).expect("key has letters");
    println!("message:   {message}");
    println!("encrypted: {secret}");
    println!(
        "decrypted: {}",
        decrypt(&secret, key).expect("key has letters")
    );

    // The same plaintext letter encrypts differently at each position.
    let repeated = encrypt("AAAAAA", "ABC").expect("key has letters");
    println!("AAAAAA with key ABC -> {repeated}");

    println!("empty key: {:?}", encrypt(message, ""));
}
