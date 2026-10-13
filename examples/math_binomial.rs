use algoforge::math::binomial::binomial;

fn main() {
    println!("C(5, 2) = {:?}", binomial(5, 2));
    println!("C(52, 5) = {:?}", binomial(52, 5));
    println!("C(100, 50) = {:?}", binomial(100, 50));

    // Row 10 of Pascal's triangle.
    let row: Vec<u64> = (0..=10).filter_map(|k| binomial(10, k)).collect();
    println!("row 10: {row:?}");
}
