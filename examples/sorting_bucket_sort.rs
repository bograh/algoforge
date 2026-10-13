use algoforge::sorting::bucket_sort::bucket_sort;

fn main() {
    let mut samples = vec![0.78, 0.17, 0.39, 0.26, 0.72, 0.94, 0.21, 0.12];
    println!("before: {samples:?}");
    match bucket_sort(&mut samples) {
        Some(()) => println!("after:  {samples:?}"),
        None => println!("rejected: non-finite input"),
    }

    let mut temps = vec![21.5, -3.0, 18.25, 30.0];
    bucket_sort(&mut temps).expect("finite values");
    println!("temperatures: {temps:?}");
}
