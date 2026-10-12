use algoforge::strings::aho_corasick::AhoCorasick;

fn main() {
    let keywords: [&[u8]; 4] = [b"he", b"she", b"his", b"hers"];
    let automaton = AhoCorasick::new(&keywords);
    let text = b"ushers and his hers";

    for m in automaton.find_all(text) {
        let word = String::from_utf8_lossy(keywords[m.pattern]);
        println!("'{word}' at byte {}", m.start);
    }
    println!("any keyword present: {}", automaton.is_match(text));
}
