use algoforge::numeric::xorshift::XorShift64;

fn main() {
    let mut rng = XorShift64::new(1);
    println!("first raw value from seed 1: {}", rng.next_u64());

    let mut rng = XorShift64::new(2024);
    let units: Vec<String> = (0..5).map(|_| format!("{:.4}", rng.next_unit())).collect();
    println!("unit values: {}", units.join(" "));

    // A zero seed would stay zero forever, so it is replaced internally.
    let mut zero = XorShift64::new(0);
    println!("zero seed still moves: {}", zero.next_u64() != 0);
}
