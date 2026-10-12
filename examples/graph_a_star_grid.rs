use algoforge::graph::a_star_grid::{a_star_grid, a_star_grid_octile};

fn main() {
    // '#' is a wall, '.' is open floor.
    let map = ["..#.....", "..#.###.", "....#...", "###.#.#.", "......#."];
    let grid: Vec<Vec<bool>> = map
        .iter()
        .map(|row| row.chars().map(|ch| ch == '#').collect())
        .collect();
    let start = (0, 0);
    let goal = (4, 7);

    match a_star_grid(&grid, start, goal) {
        Some(path) => {
            println!("4-way path has {} steps", path.len() - 1);
            let mut canvas: Vec<Vec<char>> = map.iter().map(|r| r.chars().collect()).collect();
            for &(r, c) in &path[1..path.len() - 1] {
                canvas[r][c] = '*';
            }
            for row in canvas {
                println!("{}", row.into_iter().collect::<String>());
            }
        }
        None => println!("no 4-way path"),
    }

    if let Some((cost, path)) = a_star_grid_octile(&grid, start, goal) {
        println!("8-way cost {cost} over {} cells", path.len());
    }
}
