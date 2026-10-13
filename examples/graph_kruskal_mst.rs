use algoforge::graph::kruskal_mst::{kruskal_forest, kruskal_mst};

fn main() {
    // Power grid: candidate lines between substations with build cost in millions.
    let sites = ["Alder", "Birch", "Cedar", "Dogwood", "Elm"];
    let lines = [
        (0, 1, 3),
        (0, 2, 1),
        (1, 2, 1),
        (1, 3, 7),
        (2, 3, 4),
        (3, 4, 2),
        (2, 4, 6),
    ];

    if let Some((cost, chosen)) = kruskal_mst(sites.len(), &lines) {
        println!("cheapest grid costs {cost} million");
        for (a, b, c) in chosen {
            println!("  {} - {} ({c} million)", sites[a], sites[b]);
        }
    }

    // Site 4 has no lines at all, so there is no single tree; a forest still works.
    let partial = &lines[..4];
    println!("connected? {}", kruskal_mst(sites.len(), partial).is_some());
    if let Some((cost, _)) = kruskal_forest(sites.len(), partial) {
        println!("forest cost: {cost} million");
    }
}
