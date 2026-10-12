use algoforge::strings::levenshtein::{distance, distance_within};

fn main() {
    let pairs = [
        ("kitten", "sitting"),
        ("flaw", "lawn"),
        ("saturday", "sunday"),
    ];
    for (a, b) in pairs {
        println!("{a} -> {b}: {}", distance(a.as_bytes(), b.as_bytes()));
    }

    // A spell checker only cares about candidates within two edits.
    let typo: Vec<char> = "algoritm".chars().collect();
    for word in ["algorithm", "logarithm", "gorilla"] {
        let target: Vec<char> = word.chars().collect();
        match distance_within(&typo, &target, 2) {
            Some(d) => println!("suggestion: {word} (distance {d})"),
            None => println!("rejected: {word}"),
        }
    }
}
