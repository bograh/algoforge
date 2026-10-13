use algoforge::cipher::hex::{decode, encode, encode_upper};

fn main() {
    let data = b"Hex dump: \x00\x7f\x80\xff";
    println!("lower: {}", encode(data));
    println!("upper: {}", encode_upper(data));

    let back = decode(&encode(data)).expect("encoder output is valid");
    println!("round trip ok: {}", back == data);

    println!("odd length: {:?}", decode("abc"));
    println!("not hex:    {:?}", decode("zz"));
}
