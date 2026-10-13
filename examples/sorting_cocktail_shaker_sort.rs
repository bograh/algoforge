use algoforge::sorting::cocktail_shaker_sort::{cocktail_shaker_sort, cocktail_shaker_sort_by};

fn main() {
    let mut ranks = vec![6, 2, 9, 1, 7, 3];
    println!("before: {ranks:?}");
    cocktail_shaker_sort(&mut ranks);
    println!("after:  {ranks:?}");

    let mut words = vec!["delta", "al", "charlie", "bo"];
    cocktail_shaker_sort_by(&mut words, |a, b| b.len().cmp(&a.len()));
    println!("longest first: {words:?}");
}
