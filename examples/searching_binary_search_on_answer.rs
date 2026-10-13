use algoforge::searching::binary_search_on_answer::min_satisfying;

/// Days needed to ship `parcels` with a truck that carries `capacity` parcels a day.
fn days_needed(parcels: u64, capacity: u64) -> u64 {
    parcels.div_ceil(capacity)
}

fn main() {
    let parcels = 1_000;
    let max_days = 4;
    // Smallest daily capacity that finishes within max_days.
    let capacity = min_satisfying(1, parcels, |c| days_needed(parcels, c) <= max_days);
    println!("capacity needed to ship {parcels} parcels in {max_days} days: {capacity:?}");
}
