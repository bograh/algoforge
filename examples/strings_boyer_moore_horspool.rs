use algoforge::strings::boyer_moore_horspool::{find_all, find_all_ignore_ascii_case};

fn main() {
    let text = b"HERE IS A SIMPLE EXAMPLE, another example";
    println!("exact 'EXAMPLE': {:?}", find_all(text, b"EXAMPLE"));
    println!(
        "ignoring case:   {:?}",
        find_all_ignore_ascii_case(text, b"example")
    );
}
