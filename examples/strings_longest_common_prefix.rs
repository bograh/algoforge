use algoforge::strings::longest_common_prefix::longest_common_prefix;

fn main() {
    let words = ["interview", "internet", "interval"];
    println!(
        "common prefix of {words:?}: {:?}",
        longest_common_prefix(&words)
    );

    let owned = vec![
        String::from("/usr/bin/cargo"),
        String::from("/usr/bin/rustc"),
    ];
    println!("shared directory: {:?}", longest_common_prefix(&owned));

    let unrelated = ["dog", "cat"];
    println!("unrelated words: {:?}", longest_common_prefix(&unrelated));
}
