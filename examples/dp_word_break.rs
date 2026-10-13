use algoforge::dp::word_break::{segment, word_break};

fn main() {
    let dictionary = ["pine", "apple", "pen", "applepen"];
    for text in ["pineapplepen", "pineapplepenx", "catsanddog"] {
        println!("{text}: splittable = {}", word_break(text, &dictionary));
    }

    match segment("pineapplepen", &dictionary) {
        Some(words) => println!("one split: {}", words.join(" + ")),
        None => println!("no split found"),
    }
}
