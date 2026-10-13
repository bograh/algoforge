use algoforge::math::combinations::combinations;

fn main() {
    for pair in combinations(&["red", "green", "blue", "gold"], 2) {
        println!("{}", pair.join(" + "));
    }

    let items: Vec<u32> = (1..=10).collect();
    println!(
        "choosing 3 of 10: {} subsets",
        combinations(&items, 3).len()
    );
}
