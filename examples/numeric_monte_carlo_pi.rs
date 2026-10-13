use algoforge::numeric::monte_carlo_pi::{monte_carlo_pi, monte_carlo_pi_with_error};

fn main() {
    for samples in [1_000, 100_000, 1_000_000] {
        let e = monte_carlo_pi_with_error(samples, 2024).expect("non-zero samples");
        println!(
            "{samples:>9} samples: pi ~ {:.5} (std err {:.5})",
            e.value, e.standard_error
        );
    }

    println!(
        "same seed twice: {:?}",
        monte_carlo_pi(10_000, 7) == monte_carlo_pi(10_000, 7)
    );
    println!("zero samples: {:?}", monte_carlo_pi(0, 7));
}
