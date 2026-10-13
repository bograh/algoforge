//! Bit set.
//!
//! A bit set stores membership of `0..capacity` as one bit per index, packed into
//! `u64` words. Insert, remove and lookup touch a single word. Counting uses the
//! hardware popcount per word.
//!
//! - Time: O(1) for `set`, `clear` and `get`; O(capacity / 64) for `count_ones`;
//!   O(capacity / 64 + k) to list `k` members
//! - Space: O(capacity / 64) words
/// A fixed-capacity set of indices `0..capacity`, stored as packed 64-bit words.
#[derive(Debug, Clone, PartialEq, Eq)]
///
/// # Examples
///
/// ```
/// use algoforge::bits::bit_set::BitSet;
///
/// let mut s = BitSet::new(100);
/// s.set(42);
/// s.set(99);
/// assert_eq!(s.get(42), Some(true));
/// assert_eq!(s.count_ones(), 2);
/// ```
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

    /// Iterates over the indices in the set, in increasing order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::bits::bit_set::BitSet;
    ///
    /// let mut s = BitSet::new(70);
    /// s.set(69);
    /// s.set(3);
    /// assert_eq!(s.iter_ones().collect::<Vec<_>>(), [3, 69]);
    /// ```
    pub fn iter_ones(&self) -> impl Iterator<Item = usize> + '_ {
        self.words.iter().enumerate().flat_map(|(w, &word)| {
            let mut bits = word;
            std::iter::from_fn(move || {
                if bits == 0 {
                    return None;
                }
                let b = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                Some(w * 64 + b)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_get_and_clear_across_word_boundaries() {
        let mut s = BitSet::new(130);
        for i in [0, 63, 64, 65, 129] {
            assert!(s.set(i));
            assert_eq!(s.get(i), Some(true));
        }
        assert_eq!(s.get(1), Some(false));
        assert!(s.clear(64));
        assert_eq!(s.get(64), Some(false));
        assert_eq!(s.count_ones(), 4);
    }

    #[test]
    fn out_of_range_indices_are_rejected() {
        let mut s = BitSet::new(10);
        assert!(!s.set(10));
        assert!(!s.clear(99));
        assert_eq!(s.get(10), None);
        assert_eq!(s.count_ones(), 0);
        assert_eq!(s.capacity(), 10);
    }

    #[test]
    fn setting_twice_counts_once() {
        let mut s = BitSet::new(8);
        s.set(3);
        s.set(3);
        assert_eq!(s.count_ones(), 1);
    }

    #[test]
    fn empty_capacity() {
        let s = BitSet::new(0);
        assert_eq!(s.count_ones(), 0);
        assert_eq!(s.get(0), None);
    }
    #[test]
    fn iter_ones_lists_set_indices_in_order() {
        let mut s = BitSet::new(200);
        for i in [199, 0, 64, 5, 128] {
            s.set(i);
        }
        let got: Vec<usize> = s.iter_ones().collect();
        assert_eq!(got, [0, 5, 64, 128, 199]);
        assert_eq!(got.len(), s.count_ones());
    }
}
