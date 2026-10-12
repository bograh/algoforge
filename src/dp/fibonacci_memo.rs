//! Memoized Fibonacci numbers.

/// Table of Fibonacci values computed so far, reused across lookups.
pub struct FibMemo {
    cache: Vec<Option<u64>>,
}

impl FibMemo {
    /// Creates a memo seeded with F(0) = 0 and F(1) = 1.
    pub fn new() -> Self {
        Self {
            cache: vec![Some(0), Some(1)],
        }
    }

    /// Returns F(n), or `None` if it does not fit in a `u64`.
    pub fn get(&mut self, n: usize) -> Option<u64> {
        while self.cache.len() <= n {
            let len = self.cache.len();
            let next = match (self.cache[len - 2], self.cache[len - 1]) {
                (Some(a), Some(b)) => a.checked_add(b),
                _ => None,
            };
            self.cache.push(next);
        }
        self.cache[n]
    }
}

/// Returns F(n) using a fresh memo table, or `None` on overflow.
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
}
