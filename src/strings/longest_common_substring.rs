//! Longest common substring of two sequences.

/// Returns a longest contiguous run that appears in both `a` and `b`, taken from
/// `a`. When several runs share the maximum length, the one ending earliest in
/// `a` is returned. Returns an empty slice when nothing is shared.
pub fn longest_common_substring<'a, T: PartialEq>(a: &'a [T], b: &[T]) -> &'a [T] {
    // prev[j] is the length of the common run ending at a[i - 1] and b[j - 1].
    let mut prev = vec![0; b.len() + 1];
    let mut cur = vec![0; b.len() + 1];
    let (mut best_len, mut best_end) = (0, 0);
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            cur[j] = if a[i - 1] == b[j - 1] {
                prev[j - 1] + 1
            } else {
                0
            };
            if cur[j] > best_len {
                best_len = cur[j];
                best_end = i;
            }
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    &a[best_end - best_len..best_end]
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
}
