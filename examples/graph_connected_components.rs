use algoforge::graph::connected_components::{component_sizes, connected_components};

fn main() {
    // Friendship graph: an edge means two people are connected.
    let people = ["Ana", "Ben", "Chloe", "Dev", "Eli", "Fay"];
    let mut adj = vec![Vec::new(); people.len()];
    for (a, b) in [(0, 1), (1, 2), (3, 4)] {
        adj[a].push(b);
        adj[b].push(a);
    }

    let labels = connected_components(&adj).expect("valid graph");
    let groups = labels.iter().copied().max().map_or(0, |m| m + 1);
    for g in 0..groups {
        let members: Vec<&str> = people
            .iter()
            .zip(&labels)
            .filter(|(_, &l)| l == g)
            .map(|(name, _)| *name)
            .collect();
        println!("group {g}: {}", members.join(", "));
    }

    let sizes = component_sizes(&adj).unwrap_or_default();
    println!("sizes: {sizes:?}");
}
