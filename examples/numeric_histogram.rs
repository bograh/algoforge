use algoforge::numeric::histogram::{histogram, histogram_in_range};

fn main() {
    let ages = [18.0, 22.0, 25.0, 31.0, 34.0, 38.0, 45.0, 52.0, 67.0];
    if let Some(counts) = histogram(&ages, 4) {
        for (i, count) in counts.iter().enumerate() {
            println!("bin {i}: {}", "#".repeat(*count));
        }
    }
    println!(
        "ages 30 to 60: {:?}",
        histogram_in_range(&ages, 30.0, 60.0, 3)
    );
}
