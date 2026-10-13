use algoforge::numeric::variance::{sample_variance, variance};

fn main() {
    let data = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
    println!("population variance: {:?}", variance(&data));
    println!("sample variance:     {:?}", sample_variance(&data));
    println!("empty input:         {:?}", variance(&[]));
}
