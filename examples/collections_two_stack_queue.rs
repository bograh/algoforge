use algoforge::collections::two_stack_queue::TwoStackQueue;

fn main() {
    let mut jobs = TwoStackQueue::new();
    jobs.extend(["parse", "check", "build"]);
    println!("next job: {:?}", jobs.peek());
    while let Some(job) = jobs.dequeue() {
        println!("running {job}");
        if job == "check" {
            jobs.enqueue("retest");
        }
    }
    println!("queue empty: {}", jobs.is_empty());
}
