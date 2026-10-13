use algoforge::graph::spfa::{shortest_path, spfa, SpfaError};

fn main() {
    // Cities 0..=4 with some discounted legs (negative weights) and no loops of negative total cost.
    let adj = vec![
        vec![(1, 6), (2, 7)],
        vec![(2, 8), (3, 5), (4, -4)],
        vec![(3, -3)],
        vec![(4, 9)],
        vec![],
    ];

    match spfa(&adj, 0) {
        Ok(dist) => println!("distances from 0: {dist:?}"),
        Err(SpfaError::NegativeCycle) => println!("negative cycle reachable"),
        Err(SpfaError::SourceOutOfRange) => println!("bad source"),
    }
    println!("path 0 -> 4: {:?}", shortest_path(&adj, 0, 4));
}
