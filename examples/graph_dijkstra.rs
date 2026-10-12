use algoforge::graph::dijkstra::{dijkstra, shortest_path_to};

fn main() {
    // Travel times in minutes between stops.
    let stops = ["Central", "Harbour", "Museum", "Airport", "Zoo"];
    let roads = vec![
        vec![(1, 12), (2, 5)], // Central
        vec![(3, 20)],         // Harbour
        vec![(1, 4), (4, 30)], // Museum
        vec![],                // Airport
        vec![(0, 9)],          // Zoo
    ];

    let dist = dijkstra(&roads, 0).expect("valid graph");
    for (stop, d) in stops.iter().zip(&dist) {
        match d {
            Some(m) => println!("{stop:<9} {m:>3} min"),
            None => println!("{stop:<9} unreachable"),
        }
    }

    if let Some((minutes, path)) = shortest_path_to(&roads, 0, 3) {
        let route: Vec<&str> = path.iter().map(|&v| stops[v]).collect();
        println!(
            "fastest to airport: {minutes} min via {}",
            route.join(" -> ")
        );
    }
}
