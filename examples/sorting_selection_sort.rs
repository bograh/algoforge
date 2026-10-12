use algoforge::sorting::selection_sort::{selection_sort, selection_sort_by_key};

fn main() {
    let mut scores = vec![72, 95, 48, 88, 61];
    println!("before: {scores:?}");
    selection_sort(&mut scores);
    println!("after:  {scores:?}");

    let mut names = vec!["Grace", "Ada", "Linus", "Barbara"];
    selection_sort_by_key(&mut names, |name| name.len());
    println!("by length: {names:?}");
}
