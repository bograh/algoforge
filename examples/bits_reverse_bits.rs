use algoforge::bits::reverse_bits::reverse_bits;

fn main() {
    let x: u32 = 0b1101;
    println!("{x:032b}");
    println!("{:032b}", reverse_bits(x));
}
