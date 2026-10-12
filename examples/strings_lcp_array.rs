use algoforge::strings::lcp_array::{count_distinct_substrings, lcp_array};

/// Builds a suffix array by sorting suffixes directly, which is fine for a demo.
fn suffix_array(s: &[u8]) -> Vec<usize> {
    let mut sa: Vec<usize> = (0..s.len()).collect();
    sa.sort_by(|&a, &b| s[a..].cmp(&s[b..]));
    sa
}

fn main() {
    let text = b"banana";
    let sa = suffix_array(text);
    let lcp = lcp_array(text, &sa).expect("suffix array is valid");

    for (pos, &start) in sa.iter().enumerate() {
        let suffix = String::from_utf8_lossy(&text[start..]);
        println!("sa[{pos}] = {start:>2}  lcp = {}  {suffix}", lcp[pos]);
    }
    println!(
        "distinct substrings: {:?}",
        count_distinct_substrings(text, &sa)
    );
}
