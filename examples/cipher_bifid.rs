use algoforge::cipher::bifid::{decrypt, encrypt};

fn main() {
    let key = "PLAYFAIR";
    let message = "ATTACK AT DAWN";
    let cipher = encrypt(message, key);
    println!("key:        {key}");
    println!("plaintext:  {message}");
    println!("ciphertext: {cipher}");
    println!("recovered:  {}", decrypt(&cipher, key));
}
