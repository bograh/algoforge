use algoforge::strings::anagram::{are_anagrams, group_anagrams};

fn main() {
    println!("listen / silent: {}", are_anagrams("listen", "silent"));
    println!("rust / trust:    {}", are_anagrams("rust", "trust"));

    let words = ["eat", "tea", "tan", "ate", "nat", "bat"];
    for group in group_anagrams(&words) {
        println!("{group:?}");
    }
}
