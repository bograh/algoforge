use algoforge::sorting::insertion_sort::{insertion_sort, insertion_sort_by};

fn main() {
    let mut readings = vec![21, 17, 25, 12, 19];
    println!("before: {readings:?}");
    insertion_sort(&mut readings);
    println!("after:  {readings:?}");

    let mut tasks = vec![("write", 2), ("test", 1), ("ship", 3), ("plan", 1)];
    insertion_sort_by(&mut tasks, |a, b| a.1.cmp(&b.1));
    println!("by priority (stable): {tasks:?}");
}
