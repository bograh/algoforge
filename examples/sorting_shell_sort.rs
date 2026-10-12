use algoforge::sorting::shell_sort::{shell_sort, shell_sort_by};

fn main() {
    let mut timings = vec![130, 45, 980, 12, 77, 300, 5, 61];
    println!("before: {timings:?}");
    shell_sort(&mut timings);
    println!("after:  {timings:?}");

    let mut scores = vec![10, 40, 20, 30];
    shell_sort_by(&mut scores, |a, b| b.cmp(a));
    println!("descending: {scores:?}");
}
