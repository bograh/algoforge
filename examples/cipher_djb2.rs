use algoforge::cipher::djb2::{hash, hash_xor};

fn main() {
    for word in ["", "a", "foobar", "listen", "silent"] {
        println!(
            "{word:>8} djb2 = {:>10}  djb2a = {:>10}",
            hash(word.as_bytes()),
            hash_xor(word.as_bytes())
        );
    }
    println!("anagrams differ: {}", hash(b"listen") != hash(b"silent"));
}
