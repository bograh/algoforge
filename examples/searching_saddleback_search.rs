use algoforge::searching::saddleback_search::saddleback_search;

fn main() {
    // Rows are hours, columns are minutes; both are sorted ascending.
    let grid = vec![vec![0, 15, 30], vec![60, 75, 90], vec![120, 135, 150]];
    for minutes in [90, 100] {
        match saddleback_search(&grid, &minutes) {
            Some((hour, slot)) => println!("{minutes} found at row {hour}, column {slot}"),
            None => println!("{minutes} not on the grid"),
        }
    }
}
