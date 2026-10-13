use algoforge::numeric::central_tendency::{mean, median, mode};

fn main() {
    let latencies = [12.0, 15.5, 11.0, 90.0, 14.0, 13.5];
    println!("mean:   {:?}", mean(&latencies));
    println!("median: {:?}", median(&latencies));

    let sizes = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5];
    println!("mode of sizes: {:?}", mode(&sizes));
    println!("mode of nothing: {:?}", mode::<i32>(&[]));
}
