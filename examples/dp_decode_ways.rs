use algoforge::dp::decode_ways::count_decodings;

fn main() {
    for text in ["12", "226", "11106", "06", "1x2"] {
        match count_decodings(text) {
            Some(ways) => println!("{text:>6} -> {ways} way(s)"),
            None => println!("{text:>6} -> too many to count"),
        }
    }
}
