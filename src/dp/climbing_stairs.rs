//! Climbing stairs.

/// Returns the number of distinct ways to climb `n` stairs taking one or two steps.
pub fn climbing_stairs(n: u32) -> u64 {
    // `previous` and `current` are the counts for the two most recent step totals.
    let mut previous = 1u64;
    let mut current = 1u64;
    for _ in 1..n {
        let next = previous + current;
        previous = current;
        current = next;
    }
    current
}
