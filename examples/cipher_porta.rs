use algoforge::cipher::porta::{decrypt, encrypt};

fn main() {
    let key = "GOLD";
    let message = "The treasure is buried under the old oak";
    let cipher = encrypt(message, key).expect("key is non-empty letters");
    println!("ciphertext: {cipher}");
    println!("recovered:  {}", decrypt(&cipher, key).expect("same key"));

    let twice = encrypt(&cipher, key).expect("same key");
    println!("applying encrypt twice gives the letters back: {}", twice);
}
