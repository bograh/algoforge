use algoforge::graph::lca_binary_lifting::Lca;

fn main() {
    // A small org chart: 0 is the CEO, with two managers and their reports.
    //        0
    //       / \
    //      1   2
    //     / \   \
    //    3   4   5
    let adj = vec![
        vec![1, 2],
        vec![0, 3, 4],
        vec![0, 5],
        vec![1],
        vec![1],
        vec![2],
    ];
    let tree = Lca::new(&adj, 0).expect("input is a tree");

    println!("lca(3, 4) = {:?}", tree.lca(3, 4));
    println!("lca(3, 5) = {:?}", tree.lca(3, 5));
    println!("distance(4, 5) = {:?}", tree.distance(4, 5));
    println!("2nd ancestor of 3 = {:?}", tree.kth_ancestor(3, 2));
}
