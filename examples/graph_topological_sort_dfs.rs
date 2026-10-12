use algoforge::graph::topological_sort_dfs::{find_cycle, topological_order};

fn main() {
    // Package dependencies: an edge u -> v means u depends on v, so v builds first.
    let packages = ["app", "net", "log", "json", "core"];
    let deps = vec![vec![1, 2], vec![2, 3], vec![4], vec![4], vec![]];

    if let Some(order) = topological_order(&deps) {
        let names: Vec<&str> = order.iter().map(|&p| packages[p]).collect();
        println!("build order: {}", names.join(" -> "));
    }

    // Adding core -> app creates a dependency loop.
    let mut broken = deps.clone();
    broken[4].push(0);
    match find_cycle(&broken) {
        Some(cycle) => {
            let names: Vec<&str> = cycle.iter().map(|&p| packages[p]).collect();
            println!("cycle: {} -> {}", names.join(" -> "), names[0]);
        }
        None => println!("no cycle"),
    }
}
