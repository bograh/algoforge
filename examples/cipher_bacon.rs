use algoforge::cipher::bacon::{decode, encode};

fn main() {
    let message = "Attack at dawn";
    let code = encode(message);
    println!("encoded: {code}");

    // Spaces are ignored on the way back, so grouped output also decodes.
    let grouped: Vec<&str> = code
        .as_bytes()
        .chunks(5)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect();
    println!("grouped: {}", grouped.join(" "));
    println!(
        "decoded: {}",
        decode(&grouped.join(" ")).expect("valid code")
    );

    println!("bad group: {:?}", decode("AAAAC"));
}
