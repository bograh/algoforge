//! Memoized Fibonacci numbers.
//!
//! A memo table stores every Fibonacci value computed so far. Each new entry is
//! the sum of the two before it, so a lookup only extends the table as far as
//! the requested index and later lookups below that point are constant time.
//!
//! Values are `u64`, so the table stops at F(93). Instead of failing, lookups
//! return `None` for indices whose value does not fit, and the memo records the
//! first index that overflowed.
//!
//! - Time: O(n) for the first lookup of F(n), O(1) once the table covers n
//! - Space: O(n) for the table
//! - Overflow: checked addition, no wrapping

/// Table of Fibonacci values computed so far, reused across lookups.
///
/// Once a value no longer fits in a `u64` the memo records the index of the
/// first such value, so later lookups past it return `None` immediately.
///
/// # Examples
///
/// ```
/// use algoforge::dp::fibonacci_memo::FibMemo;
///
/// let mut memo = FibMemo::new();
/// assert_eq!(memo.get(10), Some(55));
/// assert_eq!(memo.get(93), Some(12_200_160_415_121_876_738));
/// assert_eq!(memo.get(94), None);
/// ```
#[derive(Debug, Clone)]
pub struct FibMemo {
    values: Vec<u64>,
    overflow_at: Option<usize>,
}

impl Default for FibMemo {
    fn default() -> Self {
        Self::new()
    }
}

impl FibMemo {
    /// Creates a memo seeded with F(0) = 0 and F(1) = 1.
    pub fn new() -> Self {
        Self {
            values: vec![0, 1],
            overflow_at: None,
        }
    }

    /// Returns F(n), or `None` if it does not fit in a `u64`.
    pub fn get(&mut self, n: usize) -> Option<u64> {
        if self.overflow_at.is_some_and(|first| n >= first) {
            return None;
        }
        while self.values.len() <= n {
            let len = self.values.len();
            match self.values[len - 1].checked_add(self.values[len - 2]) {
                Some(next) => self.values.push(next),
                None => {
                    self.overflow_at = Some(len);
                    return None;
                }
            }
        }
        Some(self.values[n])
    }
}

/// Returns F(n) using a fresh memo table, or `None` on overflow.
///
/// # Examples
///
/// ```
/// use algoforge::dp::fibonacci_memo::fibonacci_memo;
///
/// assert_eq!(fibonacci_memo(20), Some(6765));
/// assert_eq!(fibonacci_memo(100), None);
/// ```
pub fn fibonacci_memo(n: usize) -> Option<u64> {
    FibMemo::new().get(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_values() {
        let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
        for (n, want) in expected.iter().enumerate() {
            assert_eq!(fibonacci_memo(n), Some(*want));
        }
    }

    #[test]
    fn large_value_fits_u64() {
        assert_eq!(fibonacci_memo(90), Some(2_880_067_194_370_816_120));
    }

    #[test]
    fn overflow_returns_none() {
        assert_eq!(fibonacci_memo(93), Some(12_200_160_415_121_876_738));
        assert_eq!(fibonacci_memo(94), None);
    }

    #[test]
    fn memo_is_reused_across_calls() {
        let mut memo = FibMemo::new();
        assert_eq!(memo.get(50), Some(12_586_269_025));
        assert_eq!(memo.get(10), Some(55));
        assert_eq!(memo.get(0), Some(0));
    }

    #[test]
    fn overflow_point_is_remembered() {
        let mut memo = FibMemo::default();
        assert_eq!(memo.get(100), None);
        assert_eq!(memo.overflow_at, Some(94));
        assert_eq!(memo.get(94), None);
        assert_eq!(memo.get(93), Some(12_200_160_415_121_876_738));
    }
}
