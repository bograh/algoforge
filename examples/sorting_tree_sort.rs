use algoforge::sorting::tree_sort::{tree_sort, tree_sort_by_key};

fn main() {
    let mut scores = vec![72, 15, 90, 15, 48];
    tree_sort(&mut scores);
    println!("ascending: {scores:?}");

    let mut people = vec![("Ada", 36), ("Linus", 28), ("Grace", 36)];
    tree_sort_by_key(&mut people, |p| p.1);
    println!("by age: {people:?}");
}
