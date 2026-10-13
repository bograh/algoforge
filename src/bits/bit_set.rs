//! Bit set.

/// A fixed-capacity set of indices `0..capacity`, stored as packed 64-bit words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BitSet {
    words: Vec<u64>,
    capacity: usize,
}

impl BitSet {
    /// Creates an empty set that can hold the indices `0..capacity`.
    pub fn new(capacity: usize) -> Self {
        Self {
            words: vec![0; capacity.div_ceil(64)],
            capacity,
        }
    }

    /// Returns how many indices the set can hold.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Adds `i`. Returns `false` and changes nothing if `i` is out of range.
    pub fn set(&mut self, i: usize) -> bool {
        if i >= self.capacity {
            return false;
        }
        self.words[i / 64] |= 1u64 << (i % 64);
        true
    }

    /// Removes `i`. Returns `false` if `i` is out of range.
    pub fn clear(&mut self, i: usize) -> bool {
        if i >= self.capacity {
            return false;
        }
        self.words[i / 64] &= !(1u64 << (i % 64));
        true
    }

    /// Returns whether `i` is in the set, or `None` if `i` is out of range.
    pub fn get(&self, i: usize) -> Option<bool> {
        if i >= self.capacity {
            return None;
        }
        Some(((self.words[i / 64] >> (i % 64)) & 1) == 1)
    }

    /// Returns how many indices are in the set.
    pub fn count_ones(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }
}
