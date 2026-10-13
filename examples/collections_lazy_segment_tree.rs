use algoforge::collections::lazy_segment_tree::LazySegmentTree;

fn main() {
    // Each slot is a shelf of books. Adding a range of shelves means "add 3 books to
    // shelves 2..6", and the range sum tells us how many books are on those shelves.
    let mut shelves = LazySegmentTree::from_slice(&[4, 0, 2, 7, 1, 5, 3, 6]);
    println!("books in all shelves: {:?}", shelves.range_sum(0, 8));

    shelves.range_add(2, 6, 3);
    println!(
        "after a delivery to shelves 2..6: {:?}",
        shelves.range_sum(0, 8)
    );
    println!("books on shelves 2..6: {:?}", shelves.range_sum(2, 6));

    shelves.range_add(0, 1, -2);
    println!("shelf 0 now holds {:?} books", shelves.point_get(0));
    println!("range 9..10 is invalid: {:?}", shelves.range_sum(9, 10));
}
