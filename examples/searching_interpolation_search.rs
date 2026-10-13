use algoforge::searching::interpolation_search::interpolation_search;

fn main() {
    // Evenly spaced timestamps (seconds), so interpolation probes land close to the target.
    let stamps: Vec<i64> = (0..1_000).map(|i| 1_700_000_000 + i * 60).collect();
    for t in [1_700_000_000 + 60 * 500, 1_700_000_001] {
        match interpolation_search(&stamps, t) {
            Some(i) => println!("{t} found at index {i}"),
            None => println!("{t} not present"),
        }
    }
}
