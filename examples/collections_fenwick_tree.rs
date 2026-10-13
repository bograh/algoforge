use algoforge::collections::fenwick_tree::FenwickTree;

fn main() {
    // Page views per hour for one day, loaded in one pass with from_slice.
    let mut views = FenwickTree::from_slice(&[3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5, 8]);
    println!("views in the first 6 hours: {:?}", views.prefix_sum(6));
    println!("views between hours 6 and 9: {:?}", views.range_sum(6, 9));

    // A late burst of traffic at hour 4 is added as a point update.
    views.add(4, 20);
    println!("after the burst, hours 4..6: {:?}", views.range_sum(4, 6));
    println!("hours in the day: {}", views.len());
}
