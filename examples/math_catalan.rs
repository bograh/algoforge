use algoforge::math::catalan::catalan;

fn main() {
    let first: Vec<Option<u64>> = (0..10).map(catalan).collect();
    println!("first Catalan numbers: {first:?}");

    // C(3) = 5 counts the ways to fully parenthesise four factors: ((ab)c)d, (a(bc))d, ...
    println!("C(3) = {:?}", catalan(3));
    println!("C(100) = {:?}", catalan(100));
}
