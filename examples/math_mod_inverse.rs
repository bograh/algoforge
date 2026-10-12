use algoforge::math::mod_inverse::mod_inverse;

fn main() {
    println!("3^-1 mod 7 = {:?}", mod_inverse(3, 7));
    println!("6^-1 mod 9 = {:?}", mod_inverse(6, 9));

    // RSA toy example: with e = 17 and phi(n) = 3120, the private exponent is d = 2753.
    let (e, phi) = (17, 3120);
    match mod_inverse(e, phi) {
        Some(d) => println!(
            "RSA private exponent: d = {d}, check e * d mod phi = {}",
            e * d % phi
        ),
        None => println!("e is not invertible modulo phi"),
    }
}
