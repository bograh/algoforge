use algoforge::bits::count_leading_zeros::count_leading_zeros;

fn main() {
    let values = [0u32, 1, 255, 0x0001_0000, u32::MAX];
    for value in values {
        println!(
            "{value:>10} has {:>2} leading zeros",
            count_leading_zeros(value)
        );
    }
}
