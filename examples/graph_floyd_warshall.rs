use algoforge::graph::floyd_warshall::{floyd_warshall, shortest_route};

fn main() {
    let towns = ["Ashby", "Brook", "Cedar", "Dunmore"];
    // Directed road lengths in kilometres.
    let roads = [(0, 1, 6), (1, 2, 3), (0, 2, 11), (2, 3, 4), (3, 0, 2)];

    let dist = floyd_warshall(towns.len(), &roads).expect("no negative cycles");
    println!("distance matrix (km):");
    for (from, row) in towns.iter().zip(&dist) {
        let cells: Vec<String> = row
            .iter()
            .map(|d| d.map_or("-".to_string(), |km| km.to_string()))
            .collect();
        println!("  {from:<8} {}", cells.join(" "));
    }

    if let Some(route) = shortest_route(towns.len(), &roads, 0, 3) {
        let names: Vec<&str> = route.iter().map(|&t| towns[t]).collect();
        println!("Ashby to Dunmore: {}", names.join(" -> "));
    }
}
