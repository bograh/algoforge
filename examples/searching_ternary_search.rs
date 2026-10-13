use algoforge::searching::ternary_search::ternary_search;

fn main() {
    let words = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"];
    for w in ["delta", "golf"] {
        match ternary_search(&words, &w) {
            Some(i) => println!("{w} is at index {i}"),
            None => println!("{w} is not in the list"),
        }
    }
}
