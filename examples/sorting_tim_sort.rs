use algoforge::sorting::tim_sort::{tim_sort, tim_sort_by};

fn main() {
    // Two presorted stretches joined by a few out-of-order values.
    let mut log = vec![1, 2, 3, 4, 10, 6, 7, 8, 9, 5];
    println!("before: {log:?}");
    tim_sort(&mut log);
    println!("after:  {log:?}");

    let mut events = vec![("boot", 2), ("login", 1), ("logout", 2), ("crash", 1)];
    tim_sort_by(&mut events, |a, b| a.1.cmp(&b.1));
    println!("by level (stable): {events:?}");
}
