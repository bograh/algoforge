use algoforge::dp::longest_common_subsequence::{lcs_length, longest_common_subsequence};

fn main() {
    let a: Vec<char> = "AGGTAB".chars().collect();
    let b: Vec<char> = "GXTXAYB".chars().collect();

    println!("length: {}", lcs_length(&a, &b));
    let lcs: String = longest_common_subsequence(&a, &b).into_iter().collect();
    println!("one LCS of {a:?} and {b:?}: {lcs}");

    let old = ["the", "quick", "brown", "fox"];
    let new = ["the", "slow", "brown", "dog"];
    println!("shared words: {:?}", longest_common_subsequence(&old, &new));
}
