use algoforge::graph::articulation_points::{articulation_points, is_biconnected};

fn main() {
    // Office network: switches connected by cables.
    let switches = ["Hub", "Floor1", "Floor2", "Lab", "Store", "Server"];
    let cables = [
        (0, 1), // Hub - Floor1
        (0, 2), // Hub - Floor2
        (1, 2), // Floor1 - Floor2 (redundant path)
        (2, 3), // Floor2 - Lab
        (0, 4), // Hub - Store
        (4, 5), // Store - Server
    ];

    let cut = articulation_points(switches.len(), &cables).expect("valid cables");
    println!("switches whose failure isolates part of the network:");
    for v in cut {
        println!("  {}", switches[v]);
    }
    println!(
        "fully redundant? {}",
        is_biconnected(switches.len(), &cables).unwrap_or(false)
    );
}
