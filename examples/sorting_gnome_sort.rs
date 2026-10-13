use algoforge::sorting::gnome_sort::{gnome_sort, gnome_sort_by_key};

fn main() {
    let mut steps = vec![12, 3, 8, 1, 10];
    println!("before: {steps:?}");
    gnome_sort(&mut steps);
    println!("after:  {steps:?}");

    let mut files = vec!["notes.txt", "a.md", "chapter-two.md"];
    gnome_sort_by_key(&mut files, |name| name.len());
    println!("by name length: {files:?}");
}
