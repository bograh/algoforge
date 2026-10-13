use algoforge::sorting::counting_sort::{counting_sort, counting_sort_by_key};

fn main() {
    let mut ages: Vec<u32> = vec![34, 21, 55, 21, 18, 34, 90];
    println!("before: {ages:?}");
    counting_sort(&mut ages);
    println!("after:  {ages:?}");

    let mut people = vec![("Ada", 2), ("Linus", 0), ("Grace", 2), ("Alan", 1)];
    counting_sort_by_key(&mut people, 2, |p| p.1).expect("keys are within 0..=2");
    println!("by group (stable): {people:?}");
}
