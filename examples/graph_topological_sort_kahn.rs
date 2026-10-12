use algoforge::graph::topological_sort_kahn::{topological_sort, topological_sort_smallest_first};

fn main() {
    // Build steps: an edge u -> v means step u must finish before step v.
    let steps = ["base", "walls", "roof", "wiring", "paint"];
    let adj = vec![vec![1, 3], vec![2], vec![4], vec![2], vec![]];

    let names = |order: Vec<usize>| {
        order
            .into_iter()
            .map(|v| steps[v])
            .collect::<Vec<_>>()
            .join(", ")
    };
    match topological_sort(&adj) {
        Some(order) => println!("any valid order:   {}", names(order)),
        None => println!("the plan has a cycle"),
    }
    if let Some(order) = topological_sort_smallest_first(&adj) {
        println!("smallest-first:    {}", names(order));
    }

    let cyclic = vec![vec![1], vec![0]];
    println!("cyclic plan sorts: {:?}", topological_sort(&cyclic));
}
