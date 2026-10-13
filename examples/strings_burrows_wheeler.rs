use algoforge::strings::burrows_wheeler::{bwt_decode, bwt_encode};

fn main() {
    for text in ["banana", "mississippi", "abracadabra"] {
        let (last, primary) = bwt_encode(text.as_bytes());
        let column = String::from_utf8_lossy(&last);
        println!("{text}: last column = {column}, primary row = {primary}");

        let restored = bwt_decode(&last, primary).expect("primary came from encode");
        println!("  decoded back: {}", String::from_utf8_lossy(&restored));
    }

    println!("bad row index: {:?}", bwt_decode(b"nnbaaa", 9));
}
