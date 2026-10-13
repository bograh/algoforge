use algoforge::strings::wildcard_match::is_match;

fn main() {
    let files = ["main.rs", "lib.rs", "notes.txt", "main.rs.bak"];
    let pattern = "*.rs";
    for file in files {
        println!(
            "{file:>12} matches {pattern:?}: {}",
            is_match(pattern, file)
        );
    }
    println!("escaped star: {}", is_match(r"a\*c", "a*c"));
}
