//! A Bloom filter: a compact probabilistic set.
//!
//! Each inserted item sets `k` bits in a bit array of `m` bits. A membership
//! check looks at the same `k` bits. If any of them is clear, the item was
//! definitely never inserted, so there are no false negatives. If all of them
//! are set, the answer may be a false positive. The `k` positions come from two
//! base hashes using double hashing, `h1 + i * h2`, so each item costs only two
//! hash computations however large `k` is.
//!
//! Sizing for `n` items at false positive rate `p` uses
//! `m = -n ln p / (ln 2)^2` bits and `k = (m / n) ln 2` hash functions.
//!
//! - Insert and contains: O(k) time, independent of how many items are stored
//! - Estimated false positive rate after `n` inserts: (1 - e^(-kn/m))^k
//! - Space: m bits, stored in 64-bit words
//! - Items cannot be removed, and the filter does not grow

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Fixed salt mixed into the second hash so the two base hashes differ.
const SALT: u64 = 0x9E37_79B9_7F4A_7C15;

/// A probabilistic set with no false negatives and tunable false positives.
///
/// # Examples
///
/// ```
/// use algoforge::collections::bloom_filter::BloomFilter;
///
/// let mut filter = BloomFilter::new(100, 0.01).unwrap();
/// filter.insert("apple");
/// assert!(filter.contains("apple"));
/// assert!(!filter.contains("banana"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BloomFilter {
    bits: Vec<u64>,
    bit_len: usize,
    hash_count: u32,
    len: usize,
}

impl BloomFilter {
    /// Sizes a filter for `expected_items` at the target `false_positive_rate`.
    ///
    /// Returns `None` if the rate is not strictly between 0 and 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::bloom_filter::BloomFilter;
    ///
    /// let filter = BloomFilter::new(1000, 0.01).unwrap();
    /// assert_eq!(filter.hash_count(), 7);
    /// assert!(BloomFilter::new(1000, 1.5).is_none());
    /// ```
    pub fn new(expected_items: usize, false_positive_rate: f64) -> Option<Self> {
        let valid = false_positive_rate > 0.0 && false_positive_rate < 1.0;
        if !valid {
            return None;
        }
        let n = expected_items.max(1) as f64;
        let ln2 = std::f64::consts::LN_2;
        let bits = (-n * false_positive_rate.ln() / (ln2 * ln2)).ceil();
        let hashes = (bits / n * ln2).round();
        Self::with_bits_and_hashes(bits as usize, (hashes as u32).max(1))
    }

    /// Creates a filter with an explicit number of bits and hash functions.
    ///
    /// Returns `None` if either `bit_len` or `hash_count` is zero.
    pub fn with_bits_and_hashes(bit_len: usize, hash_count: u32) -> Option<Self> {
        if bit_len == 0 || hash_count == 0 {
            return None;
        }
        Some(Self {
            bits: vec![0; bit_len.div_ceil(64)],
            bit_len,
            hash_count,
            len: 0,
        })
    }

    /// Adds `item` to the filter.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::bloom_filter::BloomFilter;
    ///
    /// let mut filter = BloomFilter::with_bits_and_hashes(256, 3).unwrap();
    /// filter.insert(&42u32);
    /// assert!(filter.contains(&42u32));
    /// assert_eq!(filter.len(), 1);
    /// ```
    pub fn insert<T: Hash + ?Sized>(&mut self, item: &T) {
        let (first, second) = hash_pair(item);
        for i in 0..self.hash_count {
            let index = self.bit_index(first, second, i);
            self.bits[index / 64] |= 1u64 << (index % 64);
        }
        self.len += 1;
    }

    /// Returns `false` if `item` was never inserted. A `true` answer may be a
    /// false positive.
    pub fn contains<T: Hash + ?Sized>(&self, item: &T) -> bool {
        let (first, second) = hash_pair(item);
        (0..self.hash_count).all(|i| {
            let index = self.bit_index(first, second, i);
            (self.bits[index / 64] & (1u64 << (index % 64))) != 0
        })
    }

    /// Merges `other` into `self`, so every item in either filter is found.
    ///
    /// Both filters must have the same bit count and hash count. Returns `false`
    /// and leaves `self` unchanged when they differ. The merged `len` is the sum
    /// of both counts, which is an upper bound because shared items are not
    /// detected.
    pub fn union_with(&mut self, other: &BloomFilter) -> bool {
        if self.bit_len != other.bit_len || self.hash_count != other.hash_count {
            return false;
        }
        for (word, other_word) in self.bits.iter_mut().zip(&other.bits) {
            *word |= *other_word;
        }
        self.len = self.len.saturating_add(other.len);
        true
    }

    /// Estimates the false positive rate for the number of items inserted so far.
    pub fn estimated_false_positive_rate(&self) -> f64 {
        if self.len == 0 {
            return 0.0;
        }
        let k = f64::from(self.hash_count);
        let m = self.bit_len as f64;
        let n = self.len as f64;
        (1.0 - (-k * n / m).exp()).powf(k)
    }

    /// Returns the number of bits in the filter.
    pub fn bit_len(&self) -> usize {
        self.bit_len
    }

    /// Returns the number of hash functions applied per item.
    pub fn hash_count(&self) -> u32 {
        self.hash_count
    }

    /// Returns how many times `insert` has been called. Duplicates are counted.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if nothing has been inserted.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Position of the `i`-th hash function: `first + i * second` modulo the size.
    fn bit_index(&self, first: u64, second: u64, i: u32) -> usize {
        let offset = second.wrapping_mul(u64::from(i));
        let combined = first.wrapping_add(offset) % self.bit_len as u64;
        combined as usize
    }
}

/// Two independent 64-bit hashes of `item`. The second is forced odd so the
/// double-hashing step never degenerates to zero.
fn hash_pair<T: Hash + ?Sized>(item: &T) -> (u64, u64) {
    let mut first = DefaultHasher::new();
    item.hash(&mut first);
    let mut second = DefaultHasher::new();
    SALT.hash(&mut second);
    item.hash(&mut second);
    (first.finish(), second.finish() | 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_parameters() {
        assert!(BloomFilter::new(10, 0.0).is_none());
        assert!(BloomFilter::new(10, 1.0).is_none());
        assert!(BloomFilter::new(10, f64::NAN).is_none());
        assert!(BloomFilter::with_bits_and_hashes(0, 3).is_none());
        assert!(BloomFilter::with_bits_and_hashes(64, 0).is_none());
    }

    #[test]
    fn sizing_matches_textbook_formula() {
        let filter = BloomFilter::new(1000, 0.01).unwrap();
        assert!((9000..10_000).contains(&filter.bit_len()));
        assert_eq!(filter.hash_count(), 7);
    }

    #[test]
    fn inserted_items_are_always_found() {
        let mut filter = BloomFilter::new(1000, 0.01).unwrap();
        for i in 0..1000u32 {
            filter.insert(&i);
        }
        assert_eq!(filter.len(), 1000);
        assert!((0..1000u32).all(|i| filter.contains(&i)));
    }

    #[test]
    fn false_positive_rate_stays_near_target() {
        let mut filter = BloomFilter::new(1000, 0.01).unwrap();
        for i in 0..1000u32 {
            filter.insert(&i);
        }
        let false_hits = (1000..11_000u32).filter(|i| filter.contains(i)).count();
        assert!(false_hits < 300, "too many false positives: {false_hits}");
        assert!(filter.estimated_false_positive_rate() < 0.02);
    }

    #[test]
    fn empty_filter_contains_nothing() {
        let filter = BloomFilter::new(10, 0.01).unwrap();
        assert!(filter.is_empty());
        assert!(!filter.contains("anything"));
        assert_eq!(filter.estimated_false_positive_rate(), 0.0);
    }

    #[test]
    fn union_finds_items_from_both_filters() {
        let mut left = BloomFilter::new(100, 0.01).unwrap();
        let mut right = BloomFilter::new(100, 0.01).unwrap();
        left.insert("left");
        right.insert("right");
        assert!(left.union_with(&right));
        assert!(left.contains("left"));
        assert!(left.contains("right"));
        assert_eq!(left.len(), 2);
    }

    #[test]
    fn union_refuses_mismatched_filters() {
        let mut small = BloomFilter::with_bits_and_hashes(64, 2).unwrap();
        let large = BloomFilter::with_bits_and_hashes(128, 2).unwrap();
        small.insert("x");
        assert!(!small.union_with(&large));
        assert_eq!(small.len(), 1);
        assert!(small.contains("x"));
    }
}
