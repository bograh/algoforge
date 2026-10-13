use algoforge::bits::popcount::popcount;

fn main() {
    for x in [0u64, 0b1011, 0xFF00, u64::MAX] {
        println!("popcount({x:#x}) = {}", popcount(x));
    }
}
