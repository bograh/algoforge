use algoforge::numeric::euler_method::{euler_solve, heun_solve};

fn main() {
    // y' = y with y(0) = 1 has the exact solution e^t.
    let exact = 1f64.exp();
    let euler = euler_solve(|_, y| y, 0.0, 1.0, 1.0, 100).expect("finite solution");
    let heun = heun_solve(|_, y| y, 0.0, 1.0, 1.0, 100).expect("finite solution");
    println!("exact e       = {exact:.8}");
    println!("Euler (100)   = {:.8}", euler.last().unwrap().1);
    println!("Heun  (100)   = {:.8}", heun.last().unwrap().1);

    // Blow-up of y' = y^2 is reported as None.
    println!(
        "blow-up: {:?}",
        euler_solve(|_, y| y * y, 0.0, 1.0, 2.0, 1000).map(|p| p.len())
    );
}
