use algoforge::collections::circular_buffer::CircularBuffer;

fn main() {
    let mut recent: CircularBuffer<u32> = CircularBuffer::new(3);
    for reading in [12, 15, 11, 18, 14] {
        if let Some(evicted) = recent.push(reading) {
            println!("dropped oldest reading {evicted}");
        }
    }

    let kept: Vec<u32> = recent.iter().copied().collect();
    println!("last three readings: {kept:?}");
    println!("oldest now: {:?}, len {}", recent.front(), recent.len());
}
