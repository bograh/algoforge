use algoforge::graph::bidirectional_bfs::{bidirectional_bfs, bidirectional_distance};

fn main() {
    // A small directed road network. Vertex 0 is home, 5 is the office.
    let roads = vec![vec![1, 2], vec![3], vec![3, 4], vec![5], vec![5], vec![]];

    match bidirectional_bfs(&roads, 0, 5) {
        Some(route) => println!("fewest-hop route: {route:?}"),
        None => println!("no route"),
    }
    println!("hops: {:?}", bidirectional_distance(&roads, 0, 5));
    println!("back again: {:?}", bidirectional_bfs(&roads, 5, 0));
}
