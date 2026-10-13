use algoforge::dp::unique_paths::{unique_paths, unique_paths_with_obstacles};

fn main() {
    println!("3 x 7 grid: {:?} routes", unique_paths(3, 7));
    println!("100 x 100 grid: {:?}", unique_paths(100, 100));

    let warehouse = vec![
        vec![false, false, false, false],
        vec![false, true, false, false],
        vec![false, false, false, true],
        vec![false, false, false, false],
    ];
    println!(
        "routes around shelves: {:?}",
        unique_paths_with_obstacles(&warehouse)
    );
}
