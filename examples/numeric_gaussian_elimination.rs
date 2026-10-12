use algoforge::numeric::gaussian_elimination::gaussian_elimination;

fn main() {
    let a = vec![
        vec![2.0, 1.0, -1.0],
        vec![-3.0, -1.0, 2.0],
        vec![-2.0, 1.0, 2.0],
    ];
    let b = [8.0, -11.0, -3.0];
    match gaussian_elimination(&a, &b) {
        Some(x) => println!("solution: {x:?}"),
        None => println!("system is singular or malformed"),
    }

    let singular = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
    println!(
        "singular system: {:?}",
        gaussian_elimination(&singular, &[1.0, 2.0])
    );
}
