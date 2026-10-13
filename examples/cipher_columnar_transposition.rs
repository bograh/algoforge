use algoforge::cipher::columnar_transposition::{decrypt, encrypt};

fn main() {
    let message = "WE ARE DISCOVERED FLEE AT ONCE";
    let key = "ZEBRAS";
    let secret = encrypt(message, key).expect("key is not empty");
    println!("key:       {key}");
    println!("encrypted: {secret}");
    println!(
        "decrypted: {}",
        decrypt(&secret, key).expect("key is not empty")
    );

    println!("empty key: {:?}", encrypt(message, ""));
}
