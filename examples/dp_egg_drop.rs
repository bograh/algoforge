use algoforge::dp::egg_drop::min_trials;

fn main() {
    println!("eggs  floors=10  floors=100  floors=1000");
    for eggs in 1..=4 {
        let row: Vec<String> = [10, 100, 1000]
            .iter()
            .map(|&floors| format!("{:>10}", format!("{:?}", min_trials(eggs, floors))))
            .collect();
        println!("{eggs:>4}  {}", row.join(" "));
    }
}
