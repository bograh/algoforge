use algoforge::searching::sentinel_linear_search::sentinel_linear_search;

fn main() {
    let mut queue = vec!["build", "test", "lint", "deploy"];
    for job in ["lint", "publish"] {
        match sentinel_linear_search(&mut queue, job) {
            Some(i) => println!("{job} is queued at position {i}"),
            None => println!("{job} is not queued"),
        }
    }
    println!("queue unchanged: {queue:?}");
}
