use algoforge::graph::dfs::{dfs_postorder, dfs_preorder, postorder_all};

fn main() {
    // Task dependencies: an edge u -> v means "u must be followed by v".
    let names = ["fetch", "parse", "index", "report", "archive"];
    let adj = vec![vec![1, 2], vec![3], vec![3], vec![], vec![0]];

    let label = |order: &[usize]| {
        order
            .iter()
            .map(|&v| names[v])
            .collect::<Vec<_>>()
            .join(" -> ")
    };
    println!("preorder from fetch:  {}", label(&dfs_preorder(&adj, 0)));
    println!("postorder from fetch: {}", label(&dfs_postorder(&adj, 0)));
    println!("postorder of all:     {}", label(&postorder_all(&adj)));
}
