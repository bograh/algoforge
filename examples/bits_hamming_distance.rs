use algoforge::bits::hamming_distance::{hamming_distance, hamming_distance_bytes};

fn main() {
    let a: u64 = 0b1011_1001;
    let b: u64 = 0b1001_0001;
    println!(
        "bit patterns differ in {} positions",
        hamming_distance(a, b)
    );

    let left = "karolin".as_bytes();
    let right = "kathrin".as_bytes();
    match hamming_distance_bytes(left, right) {
        Some(d) => println!("karolin vs kathrin: {d}"),
        None => println!("lengths differ"),
    }
}
