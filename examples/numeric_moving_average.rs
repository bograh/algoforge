use algoforge::numeric::moving_average::simple_moving_average;

fn main() {
    let prices = [10.0, 12.0, 11.0, 13.0, 15.0, 14.0, 16.0];
    match simple_moving_average(&prices, 3) {
        Some(sma) => println!("3-point SMA: {sma:?}"),
        None => println!("invalid window"),
    }

    println!(
        "window longer than data: {:?}",
        simple_moving_average(&prices, 10)
    );
}
