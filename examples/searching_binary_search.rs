use algoforge::searching::binary_search::{binary_search, binary_search_by};

fn main() {
    let primes = [2, 3, 5, 7, 11, 13, 17, 19, 23];
    println!("index of 13: {:?}", binary_search(&primes, &13));
    println!("index of 4: {:?}", binary_search(&primes, &4));

    let descending = [90, 70, 50, 30];
    println!(
        "index of 50 (descending): {:?}",
        binary_search_by(&descending, |x| 50.cmp(x))
    );
}
