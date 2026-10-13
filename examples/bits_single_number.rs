use algoforge::bits::single_number::{single_number, single_number_triple};

fn main() {
    let pairs = [17, 4, 9, 4, 17];
    println!("unpaired: {:?}", single_number(&pairs));
    let triples = [5, 5, 5, 12, 7, 7, 7];
    println!("unpaired (triples): {:?}", single_number_triple(&triples));
}
