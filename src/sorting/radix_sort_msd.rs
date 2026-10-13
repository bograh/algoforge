//! MSD radix sort.

/// Sorts a slice of `u32` values with most-significant-digit radix sort.
pub fn radix_sort_msd(data: &mut [u32]) {
    let mut buf = vec![0u32; data.len()];
    msd_rec(data, &mut buf, 24);
}

/// Sorts `data` by the byte at `shift`, then recurses into each bucket on the next byte.
/// `buf` is scratch space of the same length as `data`.
fn msd_rec(data: &mut [u32], buf: &mut [u32], shift: u32) {
    if data.len() < 2 {
        return;
    }
    // starts[d] is the first output index for digit d after the prefix sum.
    let mut starts = [0usize; 257];
    for &x in data.iter() {
        starts[((x >> shift) & 0xFF) as usize + 1] += 1;
    }
    let mut acc = 0;
    for s in starts.iter_mut() {
        acc += *s;
        *s = acc;
    }
    let mut next = starts;
    for &x in data.iter() {
        let digit = ((x >> shift) & 0xFF) as usize;
        buf[next[digit]] = x;
        next[digit] += 1;
    }
    data.copy_from_slice(buf);
    if shift == 0 {
        return;
    }
    for w in starts.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        msd_rec(&mut data[lo..hi], &mut buf[lo..hi], shift - 8);
    }
}
