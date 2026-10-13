//! Search sorted matrix.

/// Returns `(row, column)` of an element equal to `target`, where every row is
/// sorted ascending.
pub fn search_sorted_matrix<T: Ord>(matrix: &[Vec<T>], target: &T) -> Option<(usize, usize)> {
    matrix
        .iter()
        .enumerate()
        .find_map(|(r, row)| find_in_row(row, target).map(|c| (r, c)))
}

/// Binary search within one sorted row.
fn find_in_row<T: Ord>(row: &[T], target: &T) -> Option<usize> {
    let mut lo = 0;
    let mut hi = row.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match row[mid].cmp(target) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Some(mid),
        }
    }
    None
}
