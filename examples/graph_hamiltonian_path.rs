use algoforge::graph::hamiltonian_path::{hamiltonian_cycle, hamiltonian_path};

fn main() {
    // Rooms connected by one-way doors; find a tour that enters each room exactly once.
    let rooms = vec![vec![1, 2], vec![2, 3], vec![3], vec![0]];
    println!("path: {:?}", hamiltonian_path(&rooms));
    println!("cycle: {:?}", hamiltonian_cycle(&rooms));
}
