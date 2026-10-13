use algoforge::dp::maximal_square::maximal_square_area;

fn main() {
    let rows = ["10100", "10111", "11111", "10010"];
    let grid: Vec<Vec<bool>> = rows
        .iter()
        .map(|row| row.chars().map(|c| c == '1').collect())
        .collect();
    for row in &rows {
        println!("{row}");
    }
    match maximal_square_area(&grid) {
        Some(area) => println!("largest square area: {area}"),
        None => println!("grid rows have different lengths"),
    }
}
