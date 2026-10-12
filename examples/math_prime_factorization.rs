use algoforge::math::prime_factorization::prime_factorization;

fn main() {
    for n in [360u64, 97, 1 << 20, 2 * 1_000_003] {
        let parts: Vec<String> = prime_factorization(n)
            .iter()
            .map(|&(p, e)| {
                if e == 1 {
                    p.to_string()
                } else {
                    format!("{p}^{e}")
                }
            })
            .collect();
        println!("{n} = {}", parts.join(" * "));
    }
}
