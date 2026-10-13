use algoforge::collections::avl_tree::AvlTree;

fn main() {
    let mut scores = AvlTree::new();
    for (player, points) in [("ada", 300), ("linus", 120), ("grace", 450), ("ken", 90)] {
        scores.insert(points, player);
    }
    println!("height after 4 inserts: {}", scores.height());

    // Inserting in ascending order would degenerate a plain binary search tree.
    let mut ladder = AvlTree::new();
    for rung in 0..1000 {
        ladder.insert(rung, rung * 10);
    }
    println!(
        "1000 sorted inserts: height {}, balanced: {}",
        ladder.height(),
        ladder.is_balanced()
    );

    println!("ranking, lowest first:");
    for (points, player) in scores.iter() {
        println!("  {player:<6} {points}");
    }
}
