//! Columnar transposition cipher.

/// Writes `text` in rows under `key`, then reads the columns in alphabetical key order.
/// Returns `None` if `key` is empty.
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let key: Vec<char> = key.chars().collect();
    if key.is_empty() {
        return None;
    }
    let mut order: Vec<usize> = (0..key.len()).collect();
    order.sort_by_key(|&j| key[j]);
    let k = key.len();
    Some(
        order
            .iter()
            .flat_map(|&j| chars.iter().skip(j).step_by(k).copied())
            .collect(),
    )
}

/// Reverses [`encrypt`] for the same `key`. Returns `None` if `key` is empty.
pub fn decrypt(cipher: &str, key: &str) -> Option<String> {
    let chars: Vec<char> = cipher.chars().collect();
    let key: Vec<char> = key.chars().collect();
    if key.is_empty() {
        return None;
    }
    let mut order: Vec<usize> = (0..key.len()).collect();
    order.sort_by_key(|&j| key[j]);
    let (n, k) = (chars.len(), key.len());
    let mut slots: Vec<Option<char>> = vec![None; n];
    let mut offset = 0;
    for &j in &order {
        let len = (n + k - 1 - j) / k;
        for t in 0..len {
            slots[j + t * k] = Some(chars[offset + t]);
        }
        offset += len;
    }
    slots.into_iter().collect()
}
