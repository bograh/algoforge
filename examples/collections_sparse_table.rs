use algoforge::collections::sparse_table::SparseTable;

fn main() {
    let readings = vec![7, 3, 9, 4, 6, 1, 8, 2];
    println!("readings: {readings:?}");
    let table = SparseTable::new(readings);

    for range in [0..3, 2..6, 5..8, 4..4, 6..20] {
        match table.query(range.clone()) {
            Some(min) => println!("min over {range:?}: {min}"),
            None => println!("min over {range:?}: empty or out of bounds"),
        }
    }
}
