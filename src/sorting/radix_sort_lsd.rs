//! LSD radix sort.

/// Sorts a slice of `u32` values with least-significant-digit radix sort.
pub fn radix_sort_lsd(data: &mut [u32]) {
    let mut buf = vec![0u32; data.len()];
    for shift in (0..u32::BITS).step_by(8) {
        let mut counts = [0usize; 256];
        for &x in data.iter() {
            counts[((x >> shift) & 0xFF) as usize] += 1;
        }
        let mut total = 0;
        for c in counts.iter_mut() {
            let n = *c;
            *c = total;
            total += n;
        }
        for &x in data.iter() {
            let digit = ((x >> shift) & 0xFF) as usize;
            buf[counts[digit]] = x;
            counts[digit] += 1;
        }
        data.copy_from_slice(&buf);
    }
}
