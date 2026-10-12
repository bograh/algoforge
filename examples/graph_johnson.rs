use algoforge::graph::johnson::{johnson, johnson_row};

fn main() {
    // Sparse network with a discount edge (negative cost) between hubs.
    let hubs = ["North", "East", "South", "West"];
    let links = [(0, 1, 5), (1, 2, -2), (2, 3, 4), (3, 0, 1), (0, 2, 9)];

    let matrix = johnson(hubs.len(), &links).expect("no negative cycles");
    for (name, row) in hubs.iter().zip(&matrix) {
        let cells: Vec<String> = row
            .iter()
            .map(|c| c.map_or("  -".to_string(), |v| format!("{v:>3}")))
            .collect();
        println!("{name:<6}{}", cells.join(""));
    }

    let from_north = johnson_row(hubs.len(), &links, 0).unwrap();
    println!("from North, South costs {:?}", from_north[2]);

    let cyclic = [(0, 1, 1), (1, 0, -2)];
    println!("cyclic network: {:?}", johnson(2, &cyclic));
}
