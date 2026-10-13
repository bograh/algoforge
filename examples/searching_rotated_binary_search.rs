use algoforge::searching::rotated_binary_search::search_rotated;

fn main() {
    // A sorted list of version numbers that was rotated during a migration.
    let versions = [17, 18, 19, 3, 5, 8, 13];
    for v in [5, 19, 2] {
        match search_rotated(&versions, &v) {
            Some(i) => println!("version {v} found at index {i}"),
            None => println!("version {v} not found"),
        }
    }
}
