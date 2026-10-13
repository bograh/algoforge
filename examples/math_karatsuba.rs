use algoforge::math::karatsuba::{from_u128, multiply};

fn main() {
    let a = from_u128(u128::MAX);
    let product = multiply(&a, &a);
    let hex: String = product.iter().rev().map(|d| format!("{d:08x}")).collect();
    println!("(2^128 - 1)^2 = 0x{hex}");
}
