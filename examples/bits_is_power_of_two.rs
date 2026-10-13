use algoforge::bits::is_power_of_two::{is_power_of_four, is_power_of_two};

fn main() {
    for n in [1u64, 8, 16, 18, 1024] {
        println!(
            "{n}: power of two = {}, power of four = {}",
            is_power_of_two(n),
            is_power_of_four(n)
        );
    }
}
