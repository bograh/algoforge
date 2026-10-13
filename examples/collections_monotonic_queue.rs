use algoforge::collections::monotonic_queue::MonotonicQueue;
use algoforge::collections::monotonic_queue::{sliding_max, sliding_min};

fn main() {
    let readings = [18, 21, 19, 25, 24, 22, 17, 23];
    println!("readings: {readings:?}");
    println!(
        "hottest in each 3-hour window: {:?}",
        sliding_max(&readings, 3)
    );
    println!(
        "coldest in each 3-hour window: {:?}",
        sliding_min(&readings, 3)
    );

    let mut queue = MonotonicQueue::new();
    for value in [4, 9, 2] {
        queue.push(value);
    }
    println!("max {:?}, min {:?}", queue.max(), queue.min());
    println!("popped oldest: {:?}", queue.pop_front());
    println!("max {:?}, min {:?}", queue.max(), queue.min());
}
