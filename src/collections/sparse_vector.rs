//! Sparse vector.
//!
//! A vector whose zero entries are not stored. The non-zero entries live in a
//! `Vec` of `(index, value)` pairs kept sorted by index, and a zero value is
//! never stored. Lookups binary-search that list, and `add` and `dot` walk two
//! sorted lists side by side, so the cost depends on how many entries are
//! non-zero rather than on the dimension.
//!
//! - `get` and `set`: O(log nnz) to find an entry; `set` also shifts the list
//!   to insert or remove, which is O(nnz)
//! - `add` and `dot`: O(nnz(a) + nnz(b))
//! - `from_entries`: O(k log k) for k input pairs
//! - Space: O(nnz)
//! - Results that overflow `i64` are reported as `None`

use std::cmp::Ordering;

/// A vector of `i64` values that stores only its non-zero entries.
///
/// Entries are kept sorted by index and zero values are never stored, so two
/// vectors are equal exactly when they have the same dimension and values.
///
/// # Examples
///
/// ```
/// use algoforge::collections::sparse_vector::SparseVector;
///
/// let mut v = SparseVector::with_dimension(1_000);
/// v.set(3, 4);
/// v.set(999, -2);
/// assert_eq!(v.nnz(), 2);
/// assert_eq!(v.get(3), Some(4));
/// assert_eq!(v.get(4), Some(0));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseVector {
    dimension: usize,
    entries: Vec<(usize, i64)>,
}

impl SparseVector {
    /// Creates a vector of the given dimension whose entries are all zero.
    pub fn with_dimension(dimension: usize) -> Self {
        Self {
            dimension,
            entries: Vec::new(),
        }
    }

    /// Builds a vector from `(index, value)` pairs in any order.
    ///
    /// Repeated indices are summed and entries that end up zero are dropped.
    /// Returns `None` if an index is out of range or a sum overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::sparse_vector::SparseVector;
    ///
    /// let v = SparseVector::from_entries(5, [(2, 1), (2, 4), (0, 3)]).unwrap();
    /// assert_eq!(v.get(2), Some(5));
    /// assert_eq!(v.nnz(), 2);
    /// assert!(SparseVector::from_entries(5, [(5, 1)]).is_none());
    /// ```
    pub fn from_entries<I>(dimension: usize, entries: I) -> Option<Self>
    where
        I: IntoIterator<Item = (usize, i64)>,
    {
        let mut pairs: Vec<(usize, i64)> = entries.into_iter().collect();
        if pairs.iter().any(|&(index, _)| index >= dimension) {
            return None;
        }
        pairs.sort_by_key(|&(index, _)| index);
        let mut vector = Self::with_dimension(dimension);
        for (index, value) in pairs {
            match vector.entries.last_mut() {
                Some((last, total)) if *last == index => {
                    *total = total.checked_add(value)?;
                }
                _ => vector.entries.push((index, value)),
            }
        }
        vector.entries.retain(|&(_, value)| value != 0);
        Some(vector)
    }

    /// Returns the dimension of the vector, including its zero entries.
    pub fn len(&self) -> usize {
        self.dimension
    }

    /// Returns `true` if the dimension is zero.
    pub fn is_empty(&self) -> bool {
        self.dimension == 0
    }

    /// Returns the number of non-zero entries.
    pub fn nnz(&self) -> usize {
        self.entries.len()
    }

    /// Returns the value at `index`, or `None` if `index` is out of range.
    pub fn get(&self, index: usize) -> Option<i64> {
        if index >= self.dimension {
            return None;
        }
        Some(match self.find(index) {
            Ok(pos) => self.entries[pos].1,
            Err(_) => 0,
        })
    }

    /// Sets the value at `index`. Setting zero removes the entry.
    ///
    /// Returns `false`, and changes nothing, if `index` is out of range.
    pub fn set(&mut self, index: usize, value: i64) -> bool {
        if index >= self.dimension {
            return false;
        }
        match self.find(index) {
            Ok(pos) if value == 0 => {
                self.entries.remove(pos);
            }
            Ok(pos) => self.entries[pos].1 = value,
            Err(_) if value == 0 => {}
            Err(pos) => self.entries.insert(pos, (index, value)),
        }
        true
    }

    /// Returns the element-wise sum, or `None` if the dimensions differ or a sum overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::sparse_vector::SparseVector;
    ///
    /// let a = SparseVector::from_entries(4, [(0, 1), (2, 2)]).unwrap();
    /// let b = SparseVector::from_entries(4, [(2, -2), (3, 5)]).unwrap();
    /// let sum = a.add(&b).unwrap();
    /// assert_eq!(sum.nnz(), 2);
    /// assert_eq!(sum.get(2), Some(0));
    /// assert_eq!(sum.get(3), Some(5));
    /// ```
    pub fn add(&self, other: &Self) -> Option<Self> {
        if self.dimension != other.dimension {
            return None;
        }
        let mut entries = Vec::with_capacity(self.entries.len() + other.entries.len());
        let (mut i, mut j) = (0, 0);
        while i < self.entries.len() || j < other.entries.len() {
            let left = self.entries.get(i).copied();
            let right = other.entries.get(j).copied();
            let (index, value) = match (left, right) {
                (Some((li, lv)), Some((ri, rv))) => match li.cmp(&ri) {
                    Ordering::Less => {
                        i += 1;
                        (li, lv)
                    }
                    Ordering::Greater => {
                        j += 1;
                        (ri, rv)
                    }
                    Ordering::Equal => {
                        i += 1;
                        j += 1;
                        (li, lv.checked_add(rv)?)
                    }
                },
                (Some(entry), None) => {
                    i += 1;
                    entry
                }
                (None, Some(entry)) => {
                    j += 1;
                    entry
                }
                (None, None) => break,
            };
            if value != 0 {
                entries.push((index, value));
            }
        }
        Some(Self {
            dimension: self.dimension,
            entries,
        })
    }

    /// Returns the dot product, or `None` if the dimensions differ or the result overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::sparse_vector::SparseVector;
    ///
    /// let a = SparseVector::from_entries(4, [(1, 2), (3, 5)]).unwrap();
    /// let b = SparseVector::from_entries(4, [(3, 3)]).unwrap();
    /// assert_eq!(a.dot(&b), Some(15));
    /// ```
    pub fn dot(&self, other: &Self) -> Option<i64> {
        if self.dimension != other.dimension {
            return None;
        }
        let (mut i, mut j) = (0, 0);
        let mut total: i64 = 0;
        while i < self.entries.len() && j < other.entries.len() {
            let (li, lv) = self.entries[i];
            let (ri, rv) = other.entries[j];
            match li.cmp(&ri) {
                Ordering::Less => i += 1,
                Ordering::Greater => j += 1,
                Ordering::Equal => {
                    total = total.checked_add(lv.checked_mul(rv)?)?;
                    i += 1;
                    j += 1;
                }
            }
        }
        Some(total)
    }

    /// Iterates over the non-zero entries as `(index, &value)`, in index order.
    pub fn iter(&self) -> impl Iterator<Item = (usize, &i64)> + '_ {
        self.entries.iter().map(|(index, value)| (*index, value))
    }

    /// Binary-searches the sorted entries for `index`.
    ///
    /// `Ok` holds the position of the entry, `Err` the position where it would go.
    fn find(&self, index: usize) -> Result<usize, usize> {
        self.entries.binary_search_by_key(&index, |&(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vector(dimension: usize, pairs: &[(usize, i64)]) -> SparseVector {
        let mut v = SparseVector::with_dimension(dimension);
        for &(index, value) in pairs {
            assert!(v.set(index, value));
        }
        v
    }

    #[test]
    fn new_vector_is_all_zero() {
        let v = SparseVector::with_dimension(5);
        assert_eq!(v.len(), 5);
        assert!(!v.is_empty());
        assert_eq!(v.nnz(), 0);
        assert_eq!(v.get(3), Some(0));
        assert_eq!(v.get(5), None);
        assert!(SparseVector::with_dimension(0).is_empty());
    }

    #[test]
    fn set_and_get_round_trip() {
        let mut v = SparseVector::with_dimension(10);
        assert!(v.set(2, 7));
        assert!(v.set(9, -1));
        assert_eq!(v.get(2), Some(7));
        assert_eq!(v.get(9), Some(-1));
        assert_eq!(v.nnz(), 2);
        assert!(!v.set(10, 4));
        assert_eq!(v.nnz(), 2);
        assert!(v.set(2, 0));
        assert_eq!(v.get(2), Some(0));
        assert_eq!(v.nnz(), 1);
    }

    #[test]
    fn iter_yields_non_zero_entries_in_index_order() {
        let v = vector(8, &[(6, 1), (0, 4), (3, -2)]);
        let items: Vec<(usize, i64)> = v.iter().map(|(i, &x)| (i, x)).collect();
        assert_eq!(items, [(0, 4), (3, -2), (6, 1)]);
    }

    #[test]
    fn dot_product_matches_the_dense_result() {
        let a = vector(6, &[(0, 2), (3, -1), (5, 4)]);
        let b = vector(6, &[(3, 5), (4, 9), (5, -2)]);
        // -1 * 5 + 4 * -2
        assert_eq!(a.dot(&b), Some(-13));
        assert_eq!(a.dot(&SparseVector::with_dimension(6)), Some(0));
    }

    #[test]
    fn add_merges_entries_and_drops_cancelled_ones() {
        let a = vector(5, &[(1, 3), (4, 2)]);
        let b = vector(5, &[(1, -3), (2, 5), (4, 1)]);
        let sum = a.add(&b).unwrap();
        assert_eq!(sum.get(1), Some(0));
        assert_eq!(sum.get(2), Some(5));
        assert_eq!(sum.get(4), Some(3));
        assert_eq!(sum.nnz(), 2);
    }

    #[test]
    fn mismatched_dimensions_are_rejected() {
        let a = SparseVector::with_dimension(3);
        let b = SparseVector::with_dimension(4);
        assert_eq!(a.add(&b), None);
        assert_eq!(a.dot(&b), None);
    }

    #[test]
    fn overflow_is_reported_as_none() {
        let big = vector(2, &[(0, i64::MAX)]);
        let one = vector(2, &[(0, 1)]);
        assert_eq!(big.add(&one), None);
        assert_eq!(big.dot(&big), None);
    }

    #[test]
    fn from_entries_sums_duplicates_and_drops_zeros() {
        let v = SparseVector::from_entries(6, [(4, 2), (1, 5), (4, -2), (1, 1)]).unwrap();
        assert_eq!(v.get(1), Some(6));
        assert_eq!(v.get(4), Some(0));
        assert_eq!(v.nnz(), 1);
        let items: Vec<(usize, i64)> = v.iter().map(|(i, &x)| (i, x)).collect();
        assert_eq!(items, [(1, 6)]);
    }

    #[test]
    fn from_entries_rejects_out_of_range_indices() {
        assert!(SparseVector::from_entries(3, [(3, 1)]).is_none());
        assert!(SparseVector::from_entries(3, [(2, 1)]).is_some());
    }

    #[test]
    fn from_entries_reports_overflow_in_duplicates() {
        assert!(SparseVector::from_entries(2, [(0, i64::MAX), (0, 1)]).is_none());
    }
}
