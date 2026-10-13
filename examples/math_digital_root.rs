use algoforge::math::digital_root::digital_root;

fn main() {
    for n in [16u64, 942, 132_189, u64::MAX] {
        println!("digital_root({n}) = {}", digital_root(n));
    }

    // The root is the same as n mod 9, except that multiples of 9 map to 9 (and 0 to 0).
    let nine_multiples: Vec<u64> = (9..=36).step_by(9).map(digital_root).collect();
    println!("digital roots of 9, 18, 27, 36: {nine_multiples:?}");
}
