use algoforge::dp::climbing_stairs::{checked_climbing_stairs, climbing_stairs};

fn main() {
    for n in [1, 5, 10, 30] {
        println!("{n:>2} stairs: {} ways", climbing_stairs(n));
    }

    match checked_climbing_stairs(100) {
        Some(ways) => println!("100 stairs: {ways} ways"),
        None => println!("100 stairs: count does not fit in u64"),
    }
}
