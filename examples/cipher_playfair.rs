use algoforge::cipher::playfair::{decrypt, encrypt};

fn main() {
    let key = "PLAYFAIR EXAMPLE";
    let message = "Hide the gold in the tree stump";
    let secret = encrypt(message, key);
    println!("encrypted: {secret}");
    println!("decrypted: {}", decrypt(&secret, key));

    // J is folded into I, so these two messages encrypt identically.
    println!(
        "JOIN and IOIN match: {}",
        encrypt("JOIN", "KEY") == encrypt("IOIN", "KEY")
    );
}
