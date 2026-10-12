use algoforge::strings::kmp::{find_all, find_first};

fn main() {
    let text = "abracadabra abracadabra";
    let pattern = "abra";

    let positions = find_all(text.as_bytes(), pattern.as_bytes());
    println!("'{pattern}' occurs at {positions:?} in the text");

    match find_first(text.as_bytes(), b"cad") {
        Some(i) => println!("first 'cad' starts at index {i}"),
        None => println!("'cad' not found"),
    }
}
