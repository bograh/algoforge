use algoforge::strings::trie::Trie;

fn main() {
    let mut trie = Trie::new();
    for word in ["car", "cart", "care", "dog", "door"] {
        trie.insert(word);
    }

    println!("contains 'cart': {}", trie.contains("cart"));
    println!("contains 'ca':   {}", trie.contains("ca"));
    println!("any word starts with 'do': {}", trie.has_prefix("do"));
    println!("completions of 'car': {:?}", trie.words_with_prefix("car"));
}
