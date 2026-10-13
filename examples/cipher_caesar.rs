use algoforge::cipher::caesar::{brute_force, decrypt, encrypt};

fn main() {
    let message = "Meet me at the old bridge at noon.";
    let secret = encrypt(message, 7);
    println!("plain:     {message}");
    println!("encrypted: {secret}");
    println!("decrypted: {}", decrypt(&secret, 7));

    println!("brute force on the ciphertext, looking for 'meet':");
    for (shift, candidate) in brute_force(&secret) {
        if candidate.to_lowercase().contains("meet") {
            println!("  shift {shift:2}: {candidate}");
        }
    }
}
