use algoforge::cipher::beaufort::{decrypt, encrypt};

fn main() {
    let key = "FORTIFICATION";
    let message = "Defend the east wall of the castle";
    let secret = encrypt(message, key).expect("key has letters");
    println!("encrypted: {secret}");

    // The Beaufort map is its own inverse, so decrypting uses the same code.
    println!(
        "decrypted: {}",
        decrypt(&secret, key).expect("key has letters")
    );

    println!("key with no letters: {:?}", encrypt(message, "1234"));
}
