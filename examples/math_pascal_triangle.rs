use algoforge::math::pascal_triangle::triangle;

fn main() {
    let rows = triangle(7).expect("small triangle fits in u64");
    for row in &rows {
        let text: Vec<String> = row.iter().map(|v| v.to_string()).collect();
        println!("{}", text.join(" "));
    }
}
