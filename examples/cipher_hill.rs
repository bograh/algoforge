use algoforge::cipher::hill::Hill;

fn main() {
    let cipher = Hill::new(2, &[3, 3, 2, 5]).expect("key is invertible mod 26");
    let secret = cipher.encrypt("help me");
    println!("ciphertext: {secret}");
    println!(
        "decrypted:  {}",
        cipher.decrypt(&secret).unwrap_or_default()
    );

    let bad = Hill::new(2, &[2, 4, 1, 2]);
    println!("singular key accepted: {}", bad.is_some());
}
