use algoforge::strings::regex_match::regex_match;

fn main() {
    let patterns = [
        ("colou*r", "colouuur"),
        ("h.llo", "hallo"),
        ("a*b.c", "bxc"),
        ("a.*z", "abc"),
    ];
    for (pattern, text) in patterns {
        match regex_match(pattern, text) {
            Ok(hit) => println!("{pattern:>8} vs {text:<10} -> {hit}"),
            Err(e) => println!("{pattern:>8} is malformed: {e:?}"),
        }
    }
    println!("{:?}", regex_match("*oops", "x"));
}
