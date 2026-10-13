use algoforge::strings::palindrome::{is_palindrome, is_phrase_palindrome};

fn main() {
    for word in ["level", "rotor", "rust"] {
        println!(
            "{word:?} is a palindrome: {}",
            is_palindrome(word.as_bytes())
        );
    }
    let phrase = "A man, a plan, a canal: Panama";
    println!(
        "{phrase:?} reads the same backwards: {}",
        is_phrase_palindrome(phrase)
    );
    println!(
        "\"race a car\" reads the same backwards: {}",
        is_phrase_palindrome("race a car")
    );
}
