use algoforge::dp::burst_balloons::max_coins;

fn main() {
    let cases: [&[u64]; 3] = [&[1, 5], &[3, 1, 5, 8], &[7, 2, 9, 4, 1]];
    for balloons in cases {
        match max_coins(balloons) {
            Some(coins) => println!("{balloons:?} -> {coins} coins"),
            None => println!("{balloons:?} -> overflow"),
        }
    }
}
