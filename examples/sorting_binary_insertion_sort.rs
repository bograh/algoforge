use algoforge::sorting::binary_insertion_sort::{binary_insertion_sort, binary_insertion_sort_by};

fn main() {
    let mut ids = vec![42, 7, 19, 3, 25, 8];
    println!("before: {ids:?}");
    binary_insertion_sort(&mut ids);
    println!("after:  {ids:?}");

    let mut people = vec![("Noor", 31), ("Ines", 25), ("Omar", 31), ("Yuki", 25)];
    binary_insertion_sort_by(&mut people, |a, b| b.1.cmp(&a.1));
    println!("oldest first (stable): {people:?}");
}
