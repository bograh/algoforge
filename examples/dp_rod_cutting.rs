use algoforge::dp::rod_cutting::{rod_cutting, rod_cutting_pieces};

fn main() {
    // Price of a piece of length 1..=10.
    let prices = [1, 5, 8, 9, 10, 17, 17, 20, 24, 30];

    for length in [4, 8, 10] {
        println!(
            "rod of length {length} earns {}",
            rod_cutting(&prices, length)
        );
    }

    let (revenue, pieces) = rod_cutting_pieces(&prices, 8);
    println!("cut 8 into {pieces:?} for {revenue}");
}
