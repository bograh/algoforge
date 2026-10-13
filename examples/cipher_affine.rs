use algoforge::cipher::affine::{decrypt, encrypt, mod_inverse};

fn main() {
    let message = "Affine ciphers are linear, not random.";
    let (a, b) = (7, 3);
    let secret = encrypt(message, a, b).expect("7 is coprime with 26");
    println!("encrypted: {secret}");
    println!("decrypted: {}", decrypt(&secret, a, b).expect("same key"));
    println!("inverse of {a} mod 26 is {:?}", mod_inverse(a));

    for bad in [2u8, 13] {
        println!("a = {bad} is rejected: {:?}", encrypt(message, bad, b));
    }
}
