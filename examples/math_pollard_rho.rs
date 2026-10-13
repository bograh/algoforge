use algoforge::math::pollard_rho::pollard_rho;

fn main() {
    for n in [8051u64, 10_403, 999_985_999_949, 1_000_000_007] {
        match pollard_rho(n) {
            Some(d) => println!("{n} = {d} * {}", n / d),
            None => println!("{n}: no factor found (likely prime)"),
        }
    }
}
