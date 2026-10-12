use algoforge::strings::rabin_karp::{count_occurrences, find_all};

fn main() {
    let text = "the cat sat on the mat with the hat";
    let pattern = "the";
    println!(
        "'{pattern}' starts at {:?}",
        find_all(text.as_bytes(), pattern.as_bytes())
    );
    println!(
        "'at' appears {} times",
        count_occurrences(text.as_bytes(), b"at")
    );
}
