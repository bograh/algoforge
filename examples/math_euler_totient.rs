use algoforge::math::euler_totient::{euler_totient, totients_up_to};

fn main() {
    println!("phi(36) = {}", euler_totient(36));
    println!("phi(97) = {}", euler_totient(97));

    let table = totients_up_to(12);
    println!("phi(0..=12) = {table:?}");
}
