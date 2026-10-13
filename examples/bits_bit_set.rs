use algoforge::bits::bit_set::BitSet;

fn main() {
    let mut seen = BitSet::new(64);
    for id in [3, 17, 17, 40] {
        seen.set(id);
    }
    println!("distinct ids: {}", seen.count_ones());
    println!("ids in order: {:?}", seen.iter_ones().collect::<Vec<_>>());
}
