use algoforge::sorting::bottom_up_merge_sort::{bottom_up_merge_sort, bottom_up_merge_sort_by};

fn main() {
    let mut sensors = vec![64, 3, 27, 90, 15, 3, 48];
    println!("before: {sensors:?}");
    bottom_up_merge_sort(&mut sensors);
    println!("after:  {sensors:?}");

    let mut files = vec!["report.md", "a.txt", "notes.md", "b.txt"];
    bottom_up_merge_sort_by(&mut files, |a, b| a.len().cmp(&b.len()));
    println!("by name length (stable): {files:?}");
}
