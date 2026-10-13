use algoforge::numeric::exponential_smoothing::{exponential_smoothing, ExponentialSmoother};

fn main() {
    let readings = [10.0, 12.0, 11.0, 15.0, 14.0, 18.0];
    println!("alpha 0.5: {:?}", exponential_smoothing(&readings, 0.5));
    println!("alpha 0.1: {:?}", exponential_smoothing(&readings, 0.1));

    // Streaming use: one value at a time, constant memory.
    let mut smoother = ExponentialSmoother::new(0.3).expect("valid alpha");
    for x in readings {
        let s = smoother.update(x).expect("always produces a value");
        println!("input {x:5.1} -> smoothed {s:.3}");
    }

    println!(
        "alpha out of range: {:?}",
        exponential_smoothing(&readings, 1.5)
    );
}
