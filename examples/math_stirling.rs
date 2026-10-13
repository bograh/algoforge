use algoforge::math::stirling::stirling2;

fn main() {
    println!("S(4, 2) = {:?}", stirling2(4, 2));
    println!("S(10, 5) = {:?}", stirling2(10, 5));

    // The row for n = 5 sums to the Bell number B(5) = 52.
    let bell: u64 = (0..=5).filter_map(|k| stirling2(5, k)).sum();
    println!("B(5) = {bell}");
}
