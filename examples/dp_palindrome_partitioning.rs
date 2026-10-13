use algoforge::dp::palindrome_partitioning::{min_cuts, min_partition};

fn main() {
    for text in ["aab", "racecar", "abccbc"] {
        let seq: Vec<char> = text.chars().collect();
        let parts: Vec<String> = min_partition(&seq)
            .iter()
            .map(|piece| piece.iter().collect())
            .collect();
        println!("{text}: {} cut(s) -> {parts:?}", min_cuts(&seq));
    }
}
