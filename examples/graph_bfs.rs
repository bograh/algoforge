use algoforge::graph::bfs::{bfs_distances, bfs_order, shortest_path};

fn main() {
    // A small road network: 0 is the depot.
    let adj = vec![
        vec![1, 2], // 0: Depot
        vec![3],    // 1: Market
        vec![3, 4], // 2: School
        vec![5],    // 3: Hospital
        vec![5],    // 4: Library
        vec![],     // 5: Station
    ];
    println!("visit order from depot: {:?}", bfs_order(&adj, 0));
    let dist = bfs_distances(&adj, 0);
    for (v, d) in dist.iter().enumerate() {
        match d {
            Some(d) => println!("  vertex {v}: {d} hop(s)"),
            None => println!("  vertex {v}: unreachable"),
        }
    }
    println!("route to station: {:?}", shortest_path(&adj, 0, 5));
}
