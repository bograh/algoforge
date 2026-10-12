use algoforge::graph::bellman_ford::{bellman_ford, bellman_ford_all};

fn main() {
    // Route costs between stations where one leg is a negative-cost rebate.
    let stations = ["Lisbon", "Madrid", "Paris", "Rome"];
    let edges = [(0, 1, 7), (0, 2, 12), (1, 2, -4), (2, 3, 3), (1, 3, 9)];

    match bellman_ford(4, &edges, 0) {
        Some(dist) => {
            for (name, d) in stations.iter().zip(&dist) {
                match d {
                    Some(cost) => println!("{name:<8} cost {cost}"),
                    None => println!("{name:<8} unreachable"),
                }
            }
        }
        None => println!("negative cycle reachable from Lisbon"),
    }

    let loop_edges = [(0, 1, 1), (1, 0, -3)];
    println!("cycle check: {:?}", bellman_ford_all(2, &loop_edges));
}
