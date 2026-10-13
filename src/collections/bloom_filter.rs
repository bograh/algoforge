//! Bloom filter.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Fixed salt mixed into the second hash so the two base hashes differ.
const SALT: u64 = 0x9E37_79B9_7F4A_7C15;

/// A probabilistic set with no false negatives and tunable false positives.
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
