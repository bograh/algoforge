use algoforge::cipher::xor_cipher::{xor_bytes, xor_in_place};

fn main() {
    let message = b"attack at dawn";
    let key = b"K3Y";

    let secret = xor_bytes(message, key).expect("key is not empty");
    let hex: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    println!("ciphertext (hex): {hex}");
    println!(
        "decrypted: {}",
        String::from_utf8_lossy(&xor_bytes(&secret, key).expect("key is not empty"))
    );

    let mut buffer = message.to_vec();
    xor_in_place(&mut buffer, key).expect("key is not empty");
    println!("in place matches: {}", buffer == secret);
    println!("empty key: {:?}", xor_bytes(message, b""));
}
