use algoforge::dp::fibonacci_memo::{fibonacci_memo, FibMemo};

fn main() {
    let first: Vec<u64> = (0..15).filter_map(fibonacci_memo).collect();
    println!("first 15: {first:?}");

    let mut memo = FibMemo::new();
    println!("F(90)  = {:?}", memo.get(90));
    println!("F(93)  = {:?}", memo.get(93));
    println!("F(94)  = {:?} (does not fit in u64)", memo.get(94));
}
