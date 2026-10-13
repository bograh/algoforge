use algoforge::bits::next_power_of_two::{next_power_of_two, previous_power_of_two};

fn main() {
    // Round a buffer size up to a power of two for allocation alignment.
    for size in [1000u64, 4096, 5000] {
        println!(
            "{size} -> next {:?}, previous {:?}",
            next_power_of_two(size),
            previous_power_of_two(size)
        );
    }
}
