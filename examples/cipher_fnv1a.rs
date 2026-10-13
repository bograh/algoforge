use algoforge::cipher::fnv1a::{hash32, Fnv1a};

fn main() {
    for word in ["", "a", "foobar"] {
        println!("{word:>8?} -> {:08x}", hash32(word.as_bytes()));
    }

    let mut streamed = Fnv1a::new();
    streamed.update(b"foo");
    streamed.update(b"bar");
    println!(
        "streamed foobar matches: {}",
        streamed.finish() == hash32(b"foobar")
    );
}
