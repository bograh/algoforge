use algoforge::dp::coin_change_ways::coin_change_ways;

fn main() {
    let uk = [1, 2, 5, 10, 20, 50, 100, 200];
    for amount in [5, 10, 50, 200] {
        println!("ways to make {amount}p: {}", coin_change_ways(&uk, amount));
    }

    let odd = [2, 5, 3, 6];
    println!(
        "ways to make 10 with {odd:?}: {}",
        coin_change_ways(&odd, 10)
    );
}
