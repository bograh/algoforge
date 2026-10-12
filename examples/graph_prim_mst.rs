use algoforge::graph::prim_mst::{prim_forest, prim_mst};

fn main() {
    // Fibre-optic cable costs (in thousands) between towns.
    let towns = ["Oakvale", "Pinegate", "Quarry", "Rivermouth", "Stonebridge"];
    let cables = [
        (0, 1, 4),
        (0, 2, 8),
        (1, 2, 11),
        (1, 3, 8),
        (2, 3, 7),
        (2, 4, 2),
        (3, 4, 6),
    ];
    let mut adj = vec![Vec::new(); towns.len()];
    for &(a, b, cost) in &cables {
        adj[a].push((b, cost));
        adj[b].push((a, cost));
    }

    if let Some((total, edges)) = prim_mst(&adj) {
        println!("cheapest network costs {total}k");
        for (a, b, cost) in edges {
            println!("  {} <-> {} ({cost}k)", towns[a], towns[b]);
        }
    }

    // Drop the link to Stonebridge to show a forest.
    adj[4].clear();
    for row in adj.iter_mut() {
        row.retain(|&(v, _)| v != 4);
    }
    println!(
        "without Stonebridge, prim_mst: {:?}",
        prim_mst(&adj).map(|t| t.0)
    );
    println!(
        "minimum forest weight: {:?}",
        prim_forest(&adj).map(|t| t.0)
    );
}
