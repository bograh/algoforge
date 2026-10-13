use algoforge::collections::interval_set::IntervalSet;

fn main() {
    let mut busy: IntervalSet = [9_i64..11, 13..14, 10..12].into_iter().collect();
    println!("busy blocks: {:?}", busy.intervals().collect::<Vec<_>>());
    println!("11:00 to 12:00 fully booked: {}", busy.covers_range(11..12));
    println!("12:00 free: {}", !busy.contains(12));

    busy.remove(10..11);
    println!(
        "after cancelling 10:00: {:?}",
        busy.intervals().collect::<Vec<_>>()
    );
    println!("booked hours in total: {:?}", busy.total_len());
}
