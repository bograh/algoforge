use algoforge::strings::run_length_encoding::{decode, encode};

fn main() {
    let inputs = ["AAAABBBCCDAA", "wwwwaaadexxxxxxywww", "no runs"];
    for input in inputs {
        match encode(input) {
            Some(encoded) => {
                let round_trip = decode(&encoded);
                println!("{input:?} -> {encoded:?} -> {round_trip:?}");
            }
            None => println!("{input:?} cannot be encoded"),
        }
    }
    println!("'3A2' decodes to {:?}", decode("3A2"));
}
