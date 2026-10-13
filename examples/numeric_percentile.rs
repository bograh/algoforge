use algoforge::numeric::percentile::{percentile, quartiles};

fn main() {
    let response_ms = [120.0, 95.0, 310.0, 88.0, 142.0, 101.0, 97.0, 250.0];
    for p in [50.0, 90.0, 99.0] {
        println!("p{p}: {:?}", percentile(&response_ms, p));
    }
    println!("quartiles: {:?}", quartiles(&response_ms));
}
