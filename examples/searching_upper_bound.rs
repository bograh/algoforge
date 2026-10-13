use algoforge::searching::upper_bound::upper_bound;

fn main() {
    let grades = [40, 55, 55, 55, 70, 90];
    let target = 55;
    println!(
        "first grade above {target} is at index {}",
        upper_bound(&grades, &target)
    );
    println!(
        "first grade above 100 is at index {}",
        upper_bound(&grades, &100)
    );
}
