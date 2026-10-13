use algoforge::cipher::substitution::{decrypt, encrypt, is_valid_key};

fn main() {
    let key = "QWERTYUIOPASDFGHJKLZXCVBNM";
    println!("key valid: {}", is_valid_key(key));

    let message = "Meet me at the usual place";
    let cipher = encrypt(message, key).expect("key is a permutation");
    println!("ciphertext: {cipher}");
    println!(
        "recovered:  {}",
        decrypt(&cipher, key).expect("key is a permutation")
    );

    println!("bad key gives: {:?}", encrypt(message, "SHORT"));
}
