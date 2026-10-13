use algoforge::numeric::lcg::Lcg;

fn main() {
    let mut rng = Lcg::new(2024);
    let raw: Vec<u64> = (0..3).map(|_| rng.next_u64()).collect();
    println!("raw u64 values: {raw:?}");

    let mut rng = Lcg::new(2024);
    let units: Vec<String> = (0..5).map(|_| format!("{:.4}", rng.next_unit())).collect();
    println!("unit values:    {}", units.join(" "));

    let mut dice = Lcg::new(7);
    let rolls: Vec<u64> = (0..10).map(|_| dice.next_below(6).unwrap() + 1).collect();
    println!("ten d6 rolls:   {rolls:?}");

    println!("bound of zero:  {:?}", Lcg::new(1).next_below(0));
}
