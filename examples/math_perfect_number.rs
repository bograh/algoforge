use algoforge::math::perfect_number::{classify, is_perfect};

fn main() {
    let perfect: Vec<u64> = (1..10_000).filter(|&n| is_perfect(n)).collect();
    println!("perfect numbers below 10000: {perfect:?}");

    for n in [8u64, 12, 28] {
        println!("{n}: {:?}", classify(n));
    }
}
