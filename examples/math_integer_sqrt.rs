use algoforge::math::integer_sqrt::isqrt;

fn main() {
    for n in [10u64, 1_000_000, 1_000_001, u64::MAX] {
        println!("isqrt({n}) = {}", isqrt(n));
    }
}
