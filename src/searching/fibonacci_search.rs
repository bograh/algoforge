//! Fibonacci search.

use std::cmp::Ordering;

/// Returns the index of an element equal to `target` in a slice sorted ascending.
pub fn fibonacci_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    let n = data.len() as isize;
    if n == 0 {
        return None;
    }
    // Find the smallest Fibonacci number fib >= n, with its two predecessors.
    let mut fib_m2: isize = 0;
    let mut fib_m1: isize = 1;
    let mut fib: isize = 1;
    while fib < n {
        fib_m2 = fib_m1;
        fib_m1 = fib;
        fib = fib_m1 + fib_m2;
    }

    // Everything at or before `offset` has been ruled out.
    let mut offset: isize = -1;
    while fib > 1 {
        let i = (offset + fib_m2).min(n - 1);
        match data[i as usize].cmp(target) {
            Ordering::Less => {
                // Drop the left part and keep the right window.
                fib = fib_m1;
                fib_m1 = fib_m2;
                fib_m2 = fib - fib_m1;
                offset = i;
            }
            Ordering::Greater => {
                // Drop the right part and keep the left window.
                fib = fib_m2;
                fib_m1 -= fib_m2;
                fib_m2 = fib - fib_m1;
            }
            Ordering::Equal => return Some(i as usize),
        }
    }
    // One candidate may be left in the window.
    let last = offset + 1;
    if fib_m1 == 1 && last < n && data[last as usize] == *target {
        return Some(last as usize);
    }
    None
}
