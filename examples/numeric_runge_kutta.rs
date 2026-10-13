use algoforge::numeric::runge_kutta::{rk4_solve, rk4_solve_final};

fn main() {
    // y' = y with y(0) = 1 has the exact solution e^t.
    let (t, y) = rk4_solve_final(|_, y| y, 0.0, 1.0, 1.0, 100).expect("finite solution");
    println!("y({t}) ~ {y:.10} (exact {:.10})", 1f64.exp());

    // Trajectory of a logistic-type equation y' = y (1 - y), y(0) = 0.1.
    let path = rk4_solve(|_, y| y * (1.0 - y), 0.0, 0.1, 10.0, 10).expect("finite solution");
    for (t, y) in &path {
        println!("t = {t:4.1}  y = {y:.6}");
    }

    // Blow-up at t = 1 is reported as None.
    println!(
        "singular: {:?}",
        rk4_solve(|t, _| 1.0 / (t - 1.0), 0.0, 0.0, 2.0, 4)
    );
}
