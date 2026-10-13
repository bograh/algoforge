use algoforge::searching::search_sorted_matrix::search_sorted_matrix;

fn main() {
    // Each row holds the sorted sensor readings of one rack.
    let racks = vec![vec![12, 18, 25], vec![3, 9, 30, 41], vec![50, 60]];
    for reading in [30, 31] {
        match search_sorted_matrix(&racks, &reading) {
            Some((rack, slot)) => println!("reading {reading} at rack {rack}, slot {slot}"),
            None => println!("reading {reading} not found"),
        }
    }
}
