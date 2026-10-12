use algoforge::math::segmented_sieve::segmented_sieve;

fn main() {
    println!("primes in [90, 130]: {:?}", segmented_sieve(90, 130));

    let (low, high) = (1_000_000_000, 1_000_000_100);
    let found = segmented_sieve(low, high);
    println!("{} primes in [{low}, {high}]", found.len());
    println!("first few: {:?}", &found[..found.len().min(3)]);
}
