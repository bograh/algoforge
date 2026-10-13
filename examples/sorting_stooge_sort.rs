use algoforge::sorting::stooge_sort::{stooge_sort, stooge_sort_by};

fn main() {
    let mut weights = vec![14, 3, 27, 9, 21, 6];
    println!("before: {weights:?}");
    stooge_sort(&mut weights);
    println!("after:  {weights:?}");

    let mut heights = vec![160, 185, 172];
    stooge_sort_by(&mut heights, |a, b| b.cmp(a));
    println!("tallest first: {heights:?}");
}
