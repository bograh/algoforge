//! Memoized Fibonacci numbers.

/// Table of Fibonacci values computed so far, reused across lookups.
pub struct FibMemo {
    cache: Vec<Option<u64>>,
}

impl FibMemo {
    /// Creates a memo seeded with F(0) = 0 and F(1) = 1.
    pub fn new() -> Self {
        todo!()
    }

    /// Returns F(n), or `None` if it does not fit in a `u64`.
    pub fn get(&mut self, _n: usize) -> Option<u64> {
        todo!()
    }
}

/// Returns F(n) using a fresh memo table, or `None` on overflow.
pub fn fibonacci_memo(_n: usize) -> Option<u64> {
    todo!()
}
