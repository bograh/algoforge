use algoforge::math::derangements::{count, derangements};

fn main() {
    println!("n  D(n)");
    for n in 0..=8 {
        println!("{n}  {:?}", count(n));
    }

    println!("derangements of 3:");
    for d in derangements(3) {
        println!("  {d:?}");
    }
}
