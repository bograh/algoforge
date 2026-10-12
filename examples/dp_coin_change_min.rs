use algoforge::dp::coin_change_min::{coin_change_min, coin_change_min_coins};

fn main() {
    let coins = [1, 5, 10, 25];
    let amount = 63;
    match coin_change_min_coins(&coins, amount) {
        Some(picked) => println!("{amount} cents: {} coins {picked:?}", picked.len()),
        None => println!("{amount} cents cannot be made"),
    }

    let odd = [1, 3, 4];
    println!("{odd:?} for 6: {:?}", coin_change_min(&odd, 6));
    println!("[2] for 3: {:?}", coin_change_min(&[2], 3));
}
