use algoforge::cipher::isbn::{is_valid, to_isbn13};

fn main() {
    for code in ["0-306-40615-2", "978-0-306-40615-7", "0-306-40615-3"] {
        println!("{code:>18}: valid = {}", is_valid(code));
    }
    match to_isbn13("0-8044-2957-X") {
        Some(isbn13) => println!("ISBN-13 for 0-8044-2957-X: {isbn13}"),
        None => println!("not a valid ISBN-10"),
    }
}
