//! Egg drop puzzle.

/// Returns the fewest drops that always find the critical floor among `floors` floors
/// using `eggs` eggs in the worst case.
///
/// Returns `Some(0)` when there are no floors, and `None` when there are floors but no eggs.
pub fn min_trials(eggs: usize, floors: usize) -> Option<usize> {
    if floors == 0 {
        return Some(0);
    }
    if eggs == 0 {
        return None;
    }
    // With one egg, every floor must be tried from the bottom up.
    let mut best: Vec<usize> = (0..=floors).collect();
    for _ in 2..=eggs {
        let mut next = vec![0; floors + 1];
        for f in 1..=floors {
            // Dropping from floor x: if the egg breaks, x - 1 floors remain with one fewer
            // egg; if it survives, f - x floors remain above with the same eggs.
            next[f] = (1..=f).fold(usize::MAX, |acc, x| {
                acc.min(1 + best[x - 1].max(next[f - x]))
            });
        }
        best = next;
    }
    Some(best[floors])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_cases() {
        assert_eq!(min_trials(3, 0), Some(0));
        assert_eq!(min_trials(0, 5), None);
    }

    #[test]
    fn one_egg_needs_linear_search() {
        assert_eq!(min_trials(1, 10), Some(10));
        assert_eq!(min_trials(1, 1), Some(1));
    }

    #[test]
    fn classic_two_egg_cases() {
        assert_eq!(min_trials(2, 10), Some(4));
        assert_eq!(min_trials(2, 100), Some(14));
    }

    #[test]
    fn more_eggs_never_need_more_trials() {
        for floors in 1..=40 {
            let mut previous = min_trials(1, floors).unwrap();
            for eggs in 2..=5 {
                let current = min_trials(eggs, floors).unwrap();
                assert!(current <= previous);
                previous = current;
            }
        }
    }
}
