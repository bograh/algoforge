use algoforge::collections::binary_heap::BinaryHeap;

fn main() {
    // Tuples compare by priority first, so the most urgent job is popped first.
    let mut jobs = BinaryHeap::new();
    jobs.push((2, "send invoice"));
    jobs.push((9, "restore database"));
    jobs.push((5, "rotate logs"));
    jobs.push((9, "page on-call"));

    println!("next up: {:?}", jobs.peek());
    while let Some((priority, job)) = jobs.pop() {
        println!("priority {priority}: {job}");
    }

    let heap = BinaryHeap::from(vec![29, 10, 14, 37, 13]);
    println!("sorted: {:?}", heap.into_sorted_vec());
}
