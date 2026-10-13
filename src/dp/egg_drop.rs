//! Egg drop puzzle.
//!
//! Eggs break when dropped from a floor at or above a hidden critical floor, and
//! survive below it. The question is the fewest drops that always find the critical
//! floor in the worst case. The answer is the smallest `t` such that `t` drops can
//! distinguish enough outcomes: with `e` eggs, a sequence of `t` drops covers
//! `C(t,1) + ... + C(t,e)` floors. This replaces the dynamic programme over
//! (eggs, floors), which takes O(eggs * floors^2) time.
//!
//! - Time: O(t * min(e, t)) where t is the answer, and each step is a few multiplications
//! - Space: O(1)
//! - Overflow: the covered count saturates instead of wrapping

/// Returns the fewest drops that always find the critical floor among `floors` floors
/// using `eggs` eggs in the worst case.
///
/// Returns `Some(0)` when there are no floors, and `None` when there are floors but no eggs.
///
/// # Examples
///
/// ```
/// use algoforge::dp::egg_drop::min_trials;
///
/// assert_eq!(min_trials(2, 100), Some(14));
/// ```
pub fn min_trials(eggs: usize, floors: usize) -> Option<usize> {
    if floors == 0 {
        return Some(0);
    }
    if eggs == 0 {
        return None;
    }
    // With t trials and e eggs, the largest range that can be resolved is
    // C(t, 1) + C(t, 2) + ... + C(t, e) floors, which only grows with t.
    (1..).find(|&t| covered(t, eggs) >= floors)
}

/// Returns how many floors `trials` drops can distinguish with `eggs` eggs, saturating
/// at `usize::MAX`.
fn covered(trials: usize, eggs: usize) -> usize {
    let mut total: usize = 0;
    // term holds C(trials, i) as i grows.
    let mut term = 1usize;
    for i in 1..=eggs.min(trials) {
        term = match term.checked_mul(trials - i + 1) {
            Some(product) => product / i,
            None => return usize::MAX,
        };
        total = total.saturating_add(term);
    }
    total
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

    /// Straight dynamic programme over (eggs, floors), used as an independent check.
    fn dp_reference(eggs: usize, floors: usize) -> usize {
        let mut best: Vec<usize> = (0..=floors).collect();
        for _ in 2..=eggs {
            let mut next = vec![0; floors + 1];
            for f in 1..=floors {
                next[f] = (1..=f).fold(usize::MAX, |acc, x| {
                    acc.min(1 + best[x - 1].max(next[f - x]))
                });
            }
            best = next;
        }
        best[floors]
    }

    #[test]
    fn binomial_formula_matches_dynamic_programme() {
        for eggs in 1..=5 {
            for floors in 0..=40 {
                let expected = if floors == 0 {
                    0
                } else {
                    dp_reference(eggs, floors)
                };
                assert_eq!(
                    min_trials(eggs, floors),
                    Some(expected),
                    "e={eggs} f={floors}"
                );
            }
        }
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
