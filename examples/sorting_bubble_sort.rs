use algoforge::sorting::bubble_sort::{bubble_sort, bubble_sort_by};

fn main() {
    let mut numbers = vec![29, 10, 14, 37, 13];
    println!("before: {numbers:?}");
    bubble_sort(&mut numbers);
    println!("after:  {numbers:?}");

    let mut words = vec!["delta", "alpha", "charlie", "bravo"];
    bubble_sort_by(&mut words, |a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
    println!("by length: {words:?}");
}
