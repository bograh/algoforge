use algoforge::math::sieve_of_eratosthenes::sieve_of_eratosthenes;

fn main() {
    let small = sieve_of_eratosthenes(50);
    println!("primes up to 50: {small:?}");

    let big = sieve_of_eratosthenes(100_000);
    println!("there are {} primes up to 100000", big.len());
    println!("the largest is {}", big.last().copied().unwrap_or_default());
}
