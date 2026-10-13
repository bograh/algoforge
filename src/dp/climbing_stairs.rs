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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_stairs_has_one_way() {
        assert_eq!(climbing_stairs(0), 1);
    }

    #[test]
    fn first_few_values() {
        assert_eq!(climbing_stairs(1), 1);
        assert_eq!(climbing_stairs(2), 2);
        assert_eq!(climbing_stairs(3), 3);
        assert_eq!(climbing_stairs(4), 5);
    }

    #[test]
    fn larger_values_follow_fibonacci() {
        assert_eq!(climbing_stairs(5), 8);
        assert_eq!(climbing_stairs(10), 89);
        assert_eq!(climbing_stairs(20), 10946);
    }

    #[test]
    fn counts_are_monotonic() {
        // n = 0 and n = 1 both have exactly one way, so start strictly increasing at 1.
        let counts: Vec<u64> = (1..30).map(climbing_stairs).collect();
        assert!(counts.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
