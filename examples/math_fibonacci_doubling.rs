use algoforge::math::fibonacci_doubling::fibonacci;

fn main() {
    for n in [10u64, 50, 93, 94] {
        match fibonacci(n) {
            Some(f) => println!("F({n}) = {f}"),
            None => println!("F({n}) does not fit in u64"),
        }
    }
}
