use algoforge::strings::z_function::{find_all, smallest_period, z_array};

fn main() {
    let s = "aabxaab";
    println!("Z-array of {s:?}: {:?}", z_array(s.as_bytes()));

    let text = "abracadabra";
    println!("'abra' occurs at {:?}", find_all(text.as_bytes(), b"abra"));

    let periodic = "abcabcabc";
    println!(
        "smallest period of {periodic:?} is {}",
        smallest_period(periodic.as_bytes())
    );
}
