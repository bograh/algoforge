//! Sparse vector.

use std::cmp::Ordering;

/// A vector of `i64` values that stores only its non-zero entries.
///
/// Entries are kept sorted by index and zero values are never stored, so two
/// vectors are equal exactly when they have the same dimension and values.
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
