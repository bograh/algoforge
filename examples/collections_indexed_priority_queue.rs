use algoforge::collections::indexed_priority_queue::IndexedPriorityQueue;

fn main() {
    let names = ["fetch", "resize", "upload", "notify"];
    let mut queue = IndexedPriorityQueue::new(names.len());
    for (key, priority) in [30, 10, 40, 20].into_iter().enumerate() {
        queue.insert(key, priority);
    }

    // An urgent request moves "upload" to the front of the queue.
    queue.update(2, 5);
    while let Some((key, priority)) = queue.pop_min() {
        println!("{:<7} priority {priority}", names[key]);
    }
}
