use algoforge::strings::jaro_winkler::{jaro_similarity, jaro_winkler_similarity};

fn main() {
    let pairs = [
        ("MARTHA", "MARHTA"),
        ("DWAYNE", "DUANE"),
        ("DIXON", "DICKSONX"),
    ];
    for (a, b) in pairs {
        println!(
            "{a} vs {b}: jaro {:.4}, jaro-winkler {:.4}",
            jaro_similarity(a, b),
            jaro_winkler_similarity(a, b)
        );
    }
}
