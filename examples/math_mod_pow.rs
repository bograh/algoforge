use algoforge::math::mod_pow::mod_pow;

fn main() {
    println!("2^10 mod 1000 = {:?}", mod_pow(2, 10, 1000));

    let p = 1_000_000_007;
    println!("Fermat: 3^(p-1) mod p = {:?}", mod_pow(3, p - 1, p));

    println!("4^13 mod 497 = {:?}", mod_pow(4, 13, 497));
    println!("modulus 0 -> {:?}", mod_pow(2, 3, 0));
}
