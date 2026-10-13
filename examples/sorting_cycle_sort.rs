use algoforge::sorting::cycle_sort::{cycle_sort, cycle_sort_count_writes};

fn main() {
    let mut slots = vec![40, 10, 30, 20, 50];
    println!("before: {slots:?}");
    cycle_sort(&mut slots);
    println!("after:  {slots:?}");

    let mut flash = vec![3, 1, 2, 0];
    let writes = cycle_sort_count_writes(&mut flash);
    println!("sorted {flash:?} with {writes} writes");
}
