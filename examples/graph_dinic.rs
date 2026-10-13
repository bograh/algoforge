use algoforge::graph::dinic::Dinic;

fn main() {
    // A small production network: source 0, sink 5.
    let mut net = Dinic::new(6);
    let edges = [
        (0, 1, 10),
        (0, 2, 8),
        (1, 3, 6),
        (2, 3, 5),
        (1, 4, 4),
        (3, 5, 10),
        (4, 5, 7),
    ];
    for (u, v, cap) in edges {
        net.add_edge(u, v, cap);
    }
    println!("maximum flow from 0 to 5: {}", net.max_flow(0, 5));
}
