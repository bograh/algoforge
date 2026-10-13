use algoforge::sorting::radix_sort_lsd::radix_sort_lsd;

fn main() {
    let mut ids: Vec<u32> = vec![4_000_000_000, 17, 65_536, 255, 1_000_001, 3];
    println!("before: {ids:?}");
    radix_sort_lsd(&mut ids);
    println!("after:  {ids:?}");

    let mut small = vec![9, 1, 7, 1, 300];
    radix_sort_lsd(&mut small);
    println!("small:  {small:?}");
}
