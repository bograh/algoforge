use algoforge::sorting::flash_sort::flash_sort;

fn main() {
    let mut readings = vec![0.82, -0.31, 0.05, 1.47, -0.31, 0.66];
    flash_sort(&mut readings).expect("readings contain no NaN");
    println!("sorted readings: {readings:?}");

    let mut bad = vec![3.0, f64::NAN, 1.0];
    match flash_sort(&mut bad) {
        Ok(()) => println!("sorted: {bad:?}"),
        Err(e) => println!("rejected: {e}"),
    }
}
