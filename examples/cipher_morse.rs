use algoforge::cipher::morse::{decode, encode, encode_lossy};

fn main() {
    let message = "Send help at 0900";
    let code = encode(message).expect("every character has a Morse form");
    println!("{code}");
    println!("back: {}", decode(&code).expect("encoder output is valid"));

    println!("strict on '!': {:?}", encode("help!"));
    println!("lossy on '!':  {}", encode_lossy("help!"));
}
