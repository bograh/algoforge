use algoforge::numeric::linear_regression::linear_regression;

fn main() {
    // Hours studied against exam score.
    let hours = [1.0, 2.0, 3.0, 4.0, 5.0];
    let score = [52.0, 58.0, 63.0, 71.0, 74.0];

    match linear_regression(&hours, &score) {
        Some(fit) => {
            println!("score = {:.2} + {:.2} * hours", fit.intercept, fit.slope);
            println!("predicted score for 6 hours: {:.1}", fit.predict(6.0));
            if let Some(r2) = fit.r_squared(&hours, &score) {
                println!("R^2 = {r2:.4}");
            }
        }
        None => println!("could not fit a line"),
    }

    println!(
        "constant x: {:?}",
        linear_regression(&[2.0, 2.0], &[1.0, 2.0])
    );
}
