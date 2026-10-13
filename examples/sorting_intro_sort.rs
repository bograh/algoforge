use algoforge::sorting::intro_sort::{intro_sort, intro_sort_by};

fn main() {
    let mut delays = vec![120, 5, 88, 43, 9, 300, 17];
    println!("before: {delays:?}");
    intro_sort(&mut delays);
    println!("after:  {delays:?}");

    let mut scores = vec![7, 42, 19];
    intro_sort_by(&mut scores, |a, b| b.cmp(a));
    println!("descending: {scores:?}");
}
