use algoforge::math::factorial_trailing_zeros::{trailing_zeros, trailing_zeros_in_base};

fn main() {
    for n in [10, 100, 1_000, 1_000_000] {
        println!("{n}! ends in {} decimal zeros", trailing_zeros(n));
    }
    println!(
        "10! has {:?} trailing zeros in base 2",
        trailing_zeros_in_base(10, 2)
    );
    println!(
        "10! has {:?} trailing zeros in base 12",
        trailing_zeros_in_base(10, 12)
    );
}
