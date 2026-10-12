use algoforge::math::miller_rabin::is_prime;

fn main() {
    let candidates = [
        1_000_000_007,
        (1u64 << 61) - 1,
        561,
        3_215_031_751,
        u64::MAX - 58,
    ];
    for n in candidates {
        let verdict = if is_prime(n) { "prime" } else { "composite" };
        println!("{n:>20} is {verdict}");
    }
}
