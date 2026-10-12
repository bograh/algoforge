use algoforge::sorting::merge_sort::{merge_sort, merge_sort_by_key};

fn main() {
    let mut latencies = vec![113, 42, 87, 42, 9, 260];
    println!("before: {latencies:?}");
    merge_sort(&mut latencies);
    println!("after:  {latencies:?}");

    let mut orders = vec![("alice", 2), ("bob", 1), ("carol", 2), ("dan", 1)];
    merge_sort_by_key(&mut orders, |o| o.1);
    println!("by priority (stable): {orders:?}");
}
