use algoforge::cipher::rail_fence::{decrypt, encrypt};

fn main() {
    let message = "WEAREDISCOVEREDFLEEATONCE";
    for rails in [2, 3, 4] {
        let secret = encrypt(message, rails).expect("rails > 0");
        println!("{rails} rails: {secret}");
        println!("  back:    {}", decrypt(&secret, rails).expect("rails > 0"));
    }
    println!("zero rails: {:?}", encrypt(message, 0));
}
