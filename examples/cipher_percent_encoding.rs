use algoforge::cipher::percent_encoding::{decode, decode_form, encode};

fn main() {
    let query = "name=Ada Lovelace & friends/tea?";
    let encoded = encode(query.as_bytes());
    println!("encoded: {encoded}");
    let decoded = decode(&encoded).expect("valid escapes");
    println!("decoded: {}", String::from_utf8_lossy(&decoded));
    let form = decode_form("a+b%21").map(|v| String::from_utf8_lossy(&v).into_owned());
    println!("form:    {form:?}");
    println!("bad:     {:?}", decode("100%"));
}
