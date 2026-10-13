use algoforge::graph::edmonds_karp::{max_flow, min_cut};

fn main() {
    // Water pipes: capacities in litres per minute.
    let nodes = ["Reservoir", "Pump", "Valve", "Tank", "Garden"];
    let pipes = [
        (0, 1, 10),
        (0, 2, 6),
        (1, 2, 4),
        (1, 3, 8),
        (2, 4, 5),
        (3, 4, 7),
    ];
    let (source, sink) = (0, 4);

    let flow = max_flow(nodes.len(), &pipes, source, sink).expect("valid network");
    println!("{} delivers {flow} L/min to {}", nodes[source], nodes[sink]);

    let (_, side) = min_cut(nodes.len(), &pipes, source, sink).expect("valid network");
    let bottleneck: Vec<&str> = nodes
        .iter()
        .zip(&side)
        .filter(|(_, &s)| s)
        .map(|(name, _)| *name)
        .collect();
    println!("source side of the minimum cut: {}", bottleneck.join(", "));
}
