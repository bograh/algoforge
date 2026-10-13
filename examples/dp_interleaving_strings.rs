use algoforge::dp::interleaving_strings::is_interleave;

fn main() {
    let cases = [
        ("aabcc", "dbbca", "aadbbcbcac"),
        ("aabcc", "dbbca", "aadbbbaccc"),
        ("ab", "cd", "acbd"),
        ("ab", "cd", "bacd"),
    ];
    for (a, b, c) in cases {
        let verdict = if is_interleave(a, b, c) { "yes" } else { "no" };
        println!("{c} from {a} and {b}: {verdict}");
    }
}
