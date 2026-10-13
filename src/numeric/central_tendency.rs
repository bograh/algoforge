//! Central tendency: mean, median and mode.

/// Returns the arithmetic mean, or `None` for an empty slice.
pub fn mean(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    Some(data.iter().sum::<f64>() / data.len() as f64)
}

/// Returns the median, or `None` for an empty slice.
pub fn median(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    let mut sorted = data.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid])
    } else {
        Some((sorted[mid - 1] + sorted[mid]) / 2.0)
    }
}

/// Returns the most frequent value, or `None` for an empty slice.
///
/// Ties are broken by taking the smallest value.
pub fn mode<T: Ord + Clone>(data: &[T]) -> Option<T> {
    if data.is_empty() {
        return None;
    }
    let mut sorted: Vec<&T> = data.iter().collect();
    sorted.sort();
    let mut best = sorted[0];
    let mut best_count = 0;
    let mut start = 0;
    while start < sorted.len() {
        let mut end = start;
        while end < sorted.len() && sorted[end] == sorted[start] {
            end += 1;
        }
        // Runs are visited in ascending order, so a strict comparison keeps the smallest tie.
        if end - start > best_count {
            best_count = end - start;
            best = sorted[start];
        }
        start = end;
    }
    Some(best.clone())
}
