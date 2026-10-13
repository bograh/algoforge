use algoforge::collections::singly_linked_list::List;

fn main() {
    let mut steps = List::new();
    steps.push_back("fetch");
    steps.push_back("parse");
    steps.push_front("lock");
    println!("pipeline: {:?}", steps.iter().collect::<Vec<_>>());

    steps.reverse();
    println!("reversed: {:?}", steps.iter().collect::<Vec<_>>());

    while let Some(step) = steps.pop_front() {
        println!("running {step}, {} left", steps.len());
    }
}
