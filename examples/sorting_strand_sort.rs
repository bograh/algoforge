use algoforge::sorting::strand_sort::{strand_sort, strand_sort_by_key};

fn main() {
    let mut readings = vec![4, 1, 5, 2, 3, 9, 0];
    println!("before: {readings:?}");
    strand_sort(&mut readings);
    println!("after:  {readings:?}");

    let mut cities = vec!["Lagos", "Oslo", "Accra", "Rome"];
    strand_sort_by_key(&mut cities, |c| c.len());
    println!("by length: {cities:?}");
}
