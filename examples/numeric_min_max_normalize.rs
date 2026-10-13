use algoforge::numeric::min_max_normalize::{min_max, normalize, rescale};

fn main() {
    let temperatures = [14.0, 18.5, 22.0, 9.0, 30.0];
    println!("range: {:?}", min_max(&temperatures));
    println!("unit scale: {:?}", normalize(&temperatures));
    println!("percent scale: {:?}", rescale(&temperatures, 0.0, 100.0));
    println!("constant data: {:?}", normalize(&[3.0, 3.0]));
}
