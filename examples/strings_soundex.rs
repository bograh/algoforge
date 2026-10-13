use algoforge::strings::soundex::{soundex, soundex_match};

fn main() {
    for name in ["Robert", "Rupert", "Ashcraft", "Tymczak", "Lee"] {
        println!("{name:<10} -> {}", soundex(name).unwrap_or_default());
    }
    println!(
        "Robert matches Rupert: {}",
        soundex_match("Robert", "Rupert")
    );
    println!("Robert matches Rubin: {}", soundex_match("Robert", "Rubin"));
}
