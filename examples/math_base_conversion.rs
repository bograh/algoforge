use algoforge::math::base_conversion::{from_base, to_base};

fn main() {
    println!("255 in binary: {:?}", to_base(255, 2));
    println!("zz in base 36 = {:?}", from_base("zz", 36));
    println!(
        "ffffffffffffffff in hex = {:?}",
        from_base("ffffffffffffffff", 16)
    );
    println!(
        "10000000000000000 in hex = {:?}",
        from_base("10000000000000000", 16)
    );
}
