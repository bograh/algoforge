use algoforge::cipher::one_time_pad::{apply_pad, OneTimePad};

fn main() {
    // A fixed key keeps the example deterministic; real keys must be random.
    let key: Vec<u8> = (0..16)
        .map(|i| (i as u8).wrapping_mul(37).wrapping_add(11))
        .collect();
    let message = b"meet at noon";

    let cipher = apply_pad(message, &key).expect("key is long enough");
    println!("ciphertext: {cipher:02x?}");
    let plain = apply_pad(&cipher, &key).expect("same key");
    println!("decrypted:  {}", String::from_utf8_lossy(&plain));

    let mut pad = OneTimePad::new(key);
    let first = pad.apply(b"first").expect("enough key");
    println!("first message used {} key bytes", first.len());
    println!("key bytes left: {}", pad.remaining());
}
