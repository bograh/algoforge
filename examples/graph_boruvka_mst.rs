use algoforge::graph::boruvka_mst::{boruvka_forest, boruvka_mst};

fn main() {
    // Fibre links between data centres, with latency in milliseconds.
    let centres = ["Lyon", "Turin", "Geneva", "Milan", "Basel"];
    let links = [
        (0, 1, 9),
        (0, 2, 4),
        (1, 3, 3),
        (2, 4, 5),
        (2, 3, 7),
        (4, 0, 6),
        (3, 4, 8),
    ];

    if let Some((latency, tree)) = boruvka_mst(centres.len(), &links) {
        println!("backbone latency sum: {latency} ms");
        for (a, b, ms) in tree {
            println!("  {} - {} ({ms} ms)", centres[a], centres[b]);
        }
    }

    // Remove the Basel links to see the forest of the remaining sites.
    let partial: Vec<_> = links
        .iter()
        .copied()
        .filter(|&(a, b, _)| a != 4 && b != 4)
        .collect();
    println!(
        "full tree exists: {}",
        boruvka_mst(centres.len(), &partial).is_some()
    );
    println!(
        "forest weight: {:?}",
        boruvka_forest(centres.len(), &partial).map(|f| f.0)
    );
}
