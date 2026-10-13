use algoforge::strings::longest_unique_substring::longest_unique_substring;

fn main() {
    for text in ["abcabcbb", "pwwkew", "bbbbb", "aé漢é"] {
        let found = longest_unique_substring(text);
        println!("{text:>10} -> {found:?} ({} chars)", found.chars().count());
    }
}
