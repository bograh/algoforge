use algoforge::numeric::kahan_summation::{mean, sum, KahanSum};

fn main() {
    let tenths = vec![0.1; 1_000_000];
    let naive: f64 = tenths.iter().sum();
    println!("naive sum of a million 0.1s:  {naive:.10}");
    println!("kahan sum of a million 0.1s:  {:.10}", sum(&tenths));

    let mut running = KahanSum::new();
    for x in [1.0, 1e100, 1.0, -1e100] {
        running.push(x);
    }
    println!("running total with a huge term: {}", running.value());
    println!("mean of [2, 4, 9]: {:?}", mean(&[2.0, 4.0, 9.0]));
}
