use algoforge::graph::held_karp_tsp::held_karp;

fn main() {
    let dist = vec![
        vec![0, 10, 15, 20],
        vec![10, 0, 35, 25],
        vec![15, 35, 0, 30],
        vec![20, 25, 30, 0],
    ];
    match held_karp(&dist) {
        Some((cost, tour)) => println!("optimal tour {tour:?} costs {cost}"),
        None => println!("no tour exists"),
    }
}
