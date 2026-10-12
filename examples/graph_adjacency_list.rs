use algoforge::graph::adjacency_list::{build_adjacency_list, degrees, transpose};

fn main() {
    let edges = [(0, 1), (0, 2), (1, 2), (2, 3)];
    let adj = build_adjacency_list(4, &edges, true).expect("valid edges");
    println!("out-neighbours: {adj:?}");
    println!("out-degrees:    {:?}", degrees(&adj));
    println!("reversed:       {:?}", transpose(&adj));

    match build_adjacency_list(2, &[(0, 5)], true) {
        Some(_) => println!("unexpected"),
        None => println!("edge (0, 5) rejected: vertex out of range"),
    }
}
