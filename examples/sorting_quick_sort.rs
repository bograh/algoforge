use algoforge::sorting::quick_sort::{quick_sort, quick_sort_by};

fn main() {
    let mut prices = vec![19, 4, 42, 7, 23, 4, 88];
    println!("before: {prices:?}");
    quick_sort(&mut prices);
    println!("after:  {prices:?}");

    let mut words = vec!["kiwi", "banana", "apple", "cherry"];
    quick_sort_by(&mut words, |a, b| b.len().cmp(&a.len()));
    println!("longest first: {words:?}");
}
