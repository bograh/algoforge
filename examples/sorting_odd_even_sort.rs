use algoforge::sorting::odd_even_sort::{odd_even_sort, odd_even_sort_by_key};

fn main() {
    let mut lanes = vec![5, 2, 9, 1, 7, 3, 8];
    println!("before: {lanes:?}");
    odd_even_sort(&mut lanes);
    println!("after:  {lanes:?}");

    let mut parcels = vec![("tokyo", 12.5), ("lima", 3.0), ("oslo", 7.25)];
    odd_even_sort_by_key(&mut parcels, |p| (p.1 * 100.0) as u64);
    println!("by weight: {parcels:?}");
}
