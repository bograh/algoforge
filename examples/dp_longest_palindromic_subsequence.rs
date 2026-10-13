use algoforge::dp::longest_palindromic_subsequence::longest_palindromic_subsequence;

fn main() {
    for word in ["character", "bbbab", "cbbd", "racecar"] {
        let length = longest_palindromic_subsequence(word.as_bytes());
        println!("{word:<10} -> longest palindromic subsequence has length {length}");
    }

    let codes = [1, 2, 1, 3, 2, 1];
    println!(
        "codes {codes:?} -> length {}",
        longest_palindromic_subsequence(&codes)
    );
}
