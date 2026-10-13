use algoforge::sorting::comb_sort::{comb_sort, comb_sort_by};

fn main() {
    let mut values = vec![8, 4, 1, 56, 3, -44, 23];
    println!("before: {values:?}");
    comb_sort(&mut values);
    println!("after:  {values:?}");

    let mut scores = vec![61, 90, 75];
    comb_sort_by(&mut scores, |a, b| b.cmp(a));
    println!("highest first: {scores:?}");
}
