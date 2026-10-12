use algoforge::sorting::three_way_quick_sort::{three_way_quick_sort, three_way_quick_sort_by};

fn main() {
    let mut levels = vec![2, 0, 1, 2, 0, 1, 2, 0];
    println!("before: {levels:?}");
    three_way_quick_sort(&mut levels);
    println!("after:  {levels:?}");

    let mut colours = vec!["red", "green", "blue", "green", "red"];
    three_way_quick_sort_by(&mut colours, |a, b| b.cmp(a));
    println!("reverse alphabetical: {colours:?}");
}
