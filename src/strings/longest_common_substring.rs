//! Longest common substring of two sequences.
//!
//! Dynamic programming over pairs of positions: `L[i][j]` is the length of the
//! common run ending at `a[i - 1]` and `b[j - 1]`, which is `L[i - 1][j - 1] + 1`
//! on a match and `0` otherwise. The table is kept as two rolling rows, and the
//! best run is tracked while filling it.
//!
//! - Time: O(n * m)
//! - Space: O(m) for the two rows
//! - Operates on any slice of `T: PartialEq`

/// Returns a longest contiguous run that appears in both `a` and `b`, taken from
/// `a`. When several runs share the maximum length, the one ending earliest in
/// `a` is returned. Returns an empty slice when nothing is shared.
///
/// # Examples
///
/// ```
/// use algoforge::strings::longest_common_substring::longest_common_substring;
///
/// assert_eq!(longest_common_substring(b"abcdxyz", b"xyzabcd"), b"abcd");
/// ```
pub fn longest_common_substring<'a, T: PartialEq>(a: &'a [T], b: &[T]) -> &'a [T] {
    let (start, _, len) = longest_common_substring_positions(a, b);
    &a[start..start + len]
}

/// Like [`longest_common_substring`], but returns `(start_in_a, start_in_b, len)`.
/// For nothing shared, the result is `(0, 0, 0)`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::longest_common_substring::longest_common_substring_positions;
///
/// assert_eq!(longest_common_substring_positions(b"abcdxyz", b"xyzabcd"), (0, 3, 4));
/// ```
pub fn longest_common_substring_positions<T: PartialEq>(a: &[T], b: &[T]) -> (usize, usize, usize) {
    let mut prev = vec![0; b.len() + 1];
    let mut cur = vec![0; b.len() + 1];
    // Best run found so far: its length and the index just past its end in `a` and `b`.
    let (mut best_len, mut best_end_a, mut best_end_b) = (0, 0, 0);
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            cur[j] = if a[i - 1] == b[j - 1] {
                prev[j - 1] + 1
            } else {
                0
            };
            if cur[j] > best_len {
                best_len = cur[j];
                best_end_a = i;
                best_end_b = j;
            }
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    (best_end_a - best_len, best_end_b - best_len, best_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shared_run_across_inputs() {
        assert_eq!(longest_common_substring(b"abcdxyz", b"xyzabcd"), b"abcd");
        assert_eq!(longest_common_substring(b"ABABC", b"BABCA"), b"BABC");
    }

    #[test]
    fn nothing_shared_gives_empty_slice() {
        assert!(longest_common_substring(b"abc", b"xyz").is_empty());
        assert!(longest_common_substring::<u8>(&[], b"abc").is_empty());
        assert!(longest_common_substring(b"abc", b"").is_empty());
    }

    #[test]
    fn identical_inputs_return_whole_input() {
        assert_eq!(longest_common_substring(b"same", b"same"), b"same");
    }

    #[test]
    fn ties_prefer_earliest_end_in_first_input() {
        assert_eq!(longest_common_substring(b"abXcd", b"cdYab"), b"ab");
    }

    #[test]
    fn works_on_generic_elements() {
        assert_eq!(longest_common_substring(&[1, 2, 3, 9], &[7, 2, 3]), [2, 3]);
    }

    #[test]
    fn positions_report_both_starts() {
        assert_eq!(
            longest_common_substring_positions(b"abcdxyz", b"xyzabcd"),
            (0, 3, 4)
        );
        assert_eq!(
            longest_common_substring_positions(b"abc", b"xyz"),
            (0, 0, 0)
        );
    }
}
