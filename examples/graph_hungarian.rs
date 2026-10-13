use algoforge::graph::hungarian::hungarian;

fn main() {
    // Rows are workers, columns are tasks; entries are hours needed.
    let hours = vec![
        vec![9, 2, 7, 8],
        vec![6, 4, 3, 7],
        vec![5, 8, 1, 8],
        vec![7, 6, 9, 4],
    ];
    match hungarian(&hours) {
        Some((total, assign)) => {
            println!("minimum total hours: {total}");
            for (worker, task) in assign.iter().enumerate() {
                println!("worker {worker} -> task {task}");
            }
        }
        None => println!("invalid matrix"),
    }
}
