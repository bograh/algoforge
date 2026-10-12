use algoforge::dp::min_path_sum::{min_path_route, min_path_sum};

fn main() {
    // Cost of stepping onto each tile of a small map.
    let grid = vec![vec![1, 3, 1, 2], vec![1, 5, 1, 9], vec![4, 2, 1, 1]];

    println!("cost grid: {grid:?}");
    println!("cheapest total: {:?}", min_path_sum(&grid));

    if let Some((cost, path)) = min_path_route(&grid) {
        println!("route costs {cost} through {} tiles: {path:?}", path.len());
    }

    let ragged = vec![vec![1, 2], vec![3]];
    println!("ragged grid: {:?}", min_path_sum(&ragged));
}
