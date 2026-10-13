use algoforge::graph::bridges::{bridge_endpoints, bridges};

fn main() {
    // Network links; a bridge is a link whose failure splits the network.
    let routers = ["R0", "R1", "R2", "R3", "R4", "R5", "R6"];
    let links = [
        (0, 1),
        (1, 2),
        (2, 0), // core triangle
        (2, 3), // uplink to the east
        (3, 4),
        (4, 5),
        (5, 3), // east triangle
        (5, 6), // single-homed host
    ];

    let cut = bridge_endpoints(routers.len(), &links).expect("valid links");
    println!("{} single points of failure:", cut.len());
    for (a, b) in cut {
        println!("  {} <-> {}", routers[a], routers[b]);
    }

    let index = bridges(routers.len(), &links).unwrap_or_default();
    println!("bridge indices: {index:?}");
}
