use algoforge::cipher::luhn::{check_digit, is_valid};

fn main() {
    for number in ["79927398713", "4111 1111 1111 1111", "4111 1111 1111 1112"] {
        println!("{number:>22}: valid = {}", is_valid(number));
    }
    if let Some(digit) = check_digit("7992739871") {
        println!("check digit for 7992739871 is {digit}");
    }
}
