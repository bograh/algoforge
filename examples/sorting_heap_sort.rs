use algoforge::sorting::heap_sort::{heap_sort, heap_sort_by_key};

fn main() {
    let mut jobs = vec![30, 12, 45, 7, 22, 9];
    println!("before: {jobs:?}");
    heap_sort(&mut jobs);
    println!("after:  {jobs:?}");

    let mut tasks = vec![("compile", 3), ("lint", 1), ("deploy", 5), ("test", 2)];
    heap_sort_by_key(&mut tasks, |t| std::cmp::Reverse(t.1));
    println!("highest priority first: {tasks:?}");
}
