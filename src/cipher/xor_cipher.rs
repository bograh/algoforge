//! Repeating-key XOR cipher over bytes.

/// XORs each byte of `data` with the key byte at the same position, cycling through `key`.
/// Returns `None` if `key` is empty.
pub fn xor_bytes(data: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    let mut out = data.to_vec();
    xor_in_place(&mut out, key)?;
    Some(out)
}

/// XORs `data` with the repeating `key` in place. Returns `None` if `key` is empty,
/// leaving `data` unchanged.
pub fn xor_in_place(data: &mut [u8], key: &[u8]) -> Option<()> {
    if key.is_empty() {
        return None;
    }
    for (d, k) in data.iter_mut().zip(key.iter().cycle()) {
        *d ^= k;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_known_vector() {
        assert_eq!(
            xor_bytes(b"Hello", b"key"),
            Some(vec![0x23, 0x00, 0x15, 0x07, 0x0a])
        );
    }

    #[test]
    fn single_byte_key_flips_low_bit() {
        assert_eq!(xor_bytes(b"Hello", &[1]), Some(b"Idmmn".to_vec()));
    }

    #[test]
    fn applying_the_same_key_twice_restores_data() {
        let data = b"binary \x00\xff data";
        let once = xor_bytes(data, b"secret").unwrap();
        assert_eq!(xor_bytes(&once, b"secret").as_deref(), Some(&data[..]));
    }

    #[test]
    fn key_longer_than_data_uses_a_prefix() {
        assert_eq!(xor_bytes(b"ab", b"xyz"), Some(vec![0x19, 0x1b]));
    }

    #[test]
    fn empty_data_gives_empty_output() {
        assert_eq!(xor_bytes(&[], b"key"), Some(Vec::new()));
    }

    #[test]
    fn empty_key_is_rejected() {
        assert_eq!(xor_bytes(b"data", &[]), None);
    }

    #[test]
    fn in_place_matches_allocating_version() {
        let data = b"in place and allocating agree";
        let mut buf = data.to_vec();
        assert_eq!(xor_in_place(&mut buf, b"k3y"), Some(()));
        assert_eq!(Some(buf), xor_bytes(data, b"k3y"));
    }

    #[test]
    fn in_place_rejects_empty_key_and_keeps_data() {
        let mut buf = b"untouched".to_vec();
        assert_eq!(xor_in_place(&mut buf, &[]), None);
        assert_eq!(buf, b"untouched");
    }
}
