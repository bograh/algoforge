use algoforge::graph::undirected_cycle_detection::{has_undirected_cycle, spanning_forest_edges};

fn main() {
    // Cable plan between office rooms; each cable is an undirected pair.
    let rooms = ["Lobby", "Desk A", "Desk B", "Kitchen", "Meeting"];
    let cables = [(0, 1), (1, 2), (0, 3), (3, 2), (0, 4)];

    println!(
        "plan has a loop: {:?}",
        has_undirected_cycle(rooms.len(), &cables)
    );
    if let Some(keep) = spanning_forest_edges(rooms.len(), &cables) {
        println!("cables that form a tree:");
        for i in keep {
            let (a, b) = cables[i];
            println!("  {} - {}", rooms[a], rooms[b]);
        }
    }
}
