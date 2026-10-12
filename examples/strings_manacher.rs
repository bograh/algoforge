use algoforge::strings::manacher::{count_palindromic_substrings, longest_palindrome};

fn main() {
    for text in ["babad", "forgeeksskeegfor", "abacdfgdcaba"] {
        let found = longest_palindrome(text.as_bytes());
        println!(
            "{text}: longest palindrome is {:?}",
            String::from_utf8_lossy(found)
        );
    }
    println!(
        "'abba' has {} palindromic substrings",
        count_palindromic_substrings(b"abba")
    );
}
