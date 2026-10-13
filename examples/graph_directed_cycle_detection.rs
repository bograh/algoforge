use algoforge::graph::directed_cycle_detection::{find_directed_cycle, has_directed_cycle};

fn main() {
    // Service calls: an edge u -> v means service u calls service v.
    let services = ["gateway", "orders", "billing", "ledger", "audit"];
    let calls = vec![vec![1], vec![2, 4], vec![3], vec![], vec![]];

    println!("calls form a cycle: {:?}", has_directed_cycle(&calls));

    // A later change makes the ledger call back into orders.
    let mut changed = calls.clone();
    changed[3].push(1);
    println!("calls form a cycle: {:?}", has_directed_cycle(&changed));
    if let Some(cycle) = find_directed_cycle(&changed) {
        let names: Vec<&str> = cycle.iter().map(|&s| services[s]).collect();
        println!("cycle: {} -> {}", names.join(" -> "), names[0]);
    }
}
