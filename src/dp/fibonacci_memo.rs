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
