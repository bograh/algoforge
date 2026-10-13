use algoforge::strings::minimum_window_substring::minimum_window;

fn main() {
    let cases = [
        ("ADOBECODEBANC", "ABC"),
        ("this is a test string", "tist"),
        ("aabbcc", "abc"),
        ("abc", "xyz"),
    ];
    for (s, t) in cases {
        match minimum_window(s, t) {
            Some(window) => println!("cover {t:?} in {s:?}: {window:?}"),
            None => println!("cover {t:?} in {s:?}: no window"),
        }
    }
}
