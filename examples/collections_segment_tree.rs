use algoforge::collections::segment_tree::SegmentTree;

fn main() {
    // Daily temperatures; a tree of minimums answers "coldest day in a range" queries.
    let temps = [14, 11, 17, 19, 9, 12, 15, 21];
    let mut coldest = SegmentTree::new(&temps, |a: &i32, b: &i32| (*a).min(*b));

    println!("coldest overall: {:?}", coldest.query(0, temps.len()));
    println!("coldest in days 2..5: {:?}", coldest.query(2, 5));
    println!("coldest in days 5..8: {:?}", coldest.query(5, 8));

    coldest.update(4, 20);
    println!(
        "after correcting day 4, coldest in days 2..5: {:?}",
        coldest.query(2, 5)
    );
    println!("empty range: {:?}", coldest.query(3, 3));
}
