use algoforge::cipher::scytale::{decrypt_trimmed, encrypt};

fn main() {
    let message = "HELLO WORLD";
    let cipher = encrypt(message, 4).expect("four columns");
    println!("ciphertext: {cipher:?}");
    println!(
        "decrypted:  {:?}",
        decrypt_trimmed(&cipher, 4).unwrap_or_default()
    );
    println!("zero columns: {:?}", encrypt(message, 0));
}
