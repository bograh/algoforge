use algoforge::collections::union_find::UnionFind;

fn main() {
    // Ten people, paired up by shared interests. Each pair merges two groups.
    let mut groups = UnionFind::with_len(10);
    let friendships = [(0, 1), (2, 3), (1, 2), (5, 6), (8, 9), (6, 8)];
    for (a, b) in friendships {
        groups.union(a, b);
    }

    println!(
        "people: {}, groups: {}",
        groups.len(),
        groups.component_count()
    );
    println!("0 and 3 connected: {:?}", groups.connected(0, 3));
    println!("0 and 5 connected: {:?}", groups.connected(0, 5));
    println!("size of 9's group: {:?}", groups.component_size(9));
}
