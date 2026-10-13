use algoforge::dp::boolean_parenthesization::count_true;

fn main() {
    for expr in ["T^F|F", "T|F&T", "T&F^T", "T&&F"] {
        match count_true(expr) {
            Some(ways) => println!("{expr}: {ways} grouping(s) evaluate to true"),
            None => println!("{expr}: malformed expression"),
        }
    }
}
