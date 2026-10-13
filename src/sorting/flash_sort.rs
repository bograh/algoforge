//! Flash sort.

/// Sorts a slice of floating-point numbers in ascending order using flash sort.
pub fn flash_sort(data: &mut [f64]) {
    let n = data.len();
    if n < 2 {
        return;
    }
    let (min, max) = data
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &x| {
            (lo.min(x), hi.max(x))
        });
    if max <= min {
        return;
    }

    // About 0.43 n classes, as suggested by the original flash sort paper.
    let m = ((0.43 * n as f64) as usize).max(2);
    let scale = (m - 1) as f64 / (max - min);
    let class = |x: f64| (((x - min) * scale) as usize).min(m - 1);

    // ends[k]: exclusive end of class k, from a prefix sum of class sizes.
    let mut ends = vec![0usize; m];
    for &x in data.iter() {
        ends[class(x)] += 1;
    }
    for k in 1..m {
        ends[k] += ends[k - 1];
    }

    // next[k]: slots of class k at or above next[k] are filled, and they count down.
    let mut next = ends.clone();
    let mut j = 0;
    let mut placed = 0;
    while placed < n {
        let c = class(data[j]);
        if next[c] <= j && j < ends[c] {
            // Already in its final class region.
            j += 1;
            continue;
        }
        // Follow the cycle that starts at j, dropping each element into its class.
        let mut flash = data[j];
        loop {
            let c = class(flash);
            next[c] -= 1;
            placed += 1;
            let p = next[c];
            if p == j {
                data[j] = flash;
                break;
            }
            std::mem::swap(&mut data[p], &mut flash);
        }
    }

    // Classes are now in order; insertion sort fixes the order inside each class.
    for i in 1..n {
        let mut j = i;
        while j > 0 && data[j - 1] > data[j] {
            data.swap(j - 1, j);
            j -= 1;
        }
    }
}
