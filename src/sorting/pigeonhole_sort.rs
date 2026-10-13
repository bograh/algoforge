//! Pigeonhole sort.

/// Sorts a slice of integers in ascending order using pigeonhole sort.
pub fn pigeonhole_sort<T: Copy + Into<i64>>(data: &mut [T]) {
    let keys: Vec<i64> = data.iter().map(|&x| x.into()).collect();
    let (Some(&min), Some(&max)) = (keys.iter().min(), keys.iter().max()) else {
        return;
    };
    let span = (i128::from(max) - i128::from(min)) as usize + 1;

    // One hole per possible key. Each hole counts its values and keeps one copy.
    let mut counts = vec![0usize; span];
    let mut value: Vec<Option<T>> = vec![None; span];
    for (&x, &key) in data.iter().zip(&keys) {
        let hole = (i128::from(key) - i128::from(min)) as usize;
        counts[hole] += 1;
        value[hole] = Some(x);
    }

    // Empty the holes in key order back into the slice.
    let mut next = 0;
    for (hole, &count) in counts.iter().enumerate() {
        if let Some(x) = value[hole] {
            data[next..next + count].fill(x);
            next += count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed >> 33
    }

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<u8> = vec![];
        pigeonhole_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![5i32];
        pigeonhole_sort(&mut one);
        assert_eq!(one, [5]);
    }

    #[test]
    fn sorts_negative_and_duplicate_values() {
        let mut v = vec![3, -2, 0, -2, 7, 3];
        pigeonhole_sort(&mut v);
        assert_eq!(v, [-2, -2, 0, 3, 3, 7]);
    }

    #[test]
    fn sorts_all_byte_values_reversed() {
        let mut v: Vec<u8> = (0..=255).rev().collect();
        pigeonhole_sort(&mut v);
        assert_eq!(v, (0..=255).collect::<Vec<u8>>());
    }

    #[test]
    fn sorts_small_range_with_many_duplicates() {
        let mut v: Vec<i16> = (0..200).map(|i| (i * 7 % 5) as i16 - 2).collect();
        let mut expected = v.clone();
        expected.sort();
        pigeonhole_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut seed = 99;
        let mut v: Vec<i32> = (0..300)
            .map(|_| (lcg(&mut seed) % 500) as i32 - 250)
            .collect();
        let mut expected = v.clone();
        expected.sort();
        pigeonhole_sort(&mut v);
        assert_eq!(v, expected);
    }
}
