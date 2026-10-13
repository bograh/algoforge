//! Longest palindromic subsequence.

/// Returns the length of the longest subsequence of `items` that reads the same
/// forwards and backwards.
pub fn longest_palindromic_subsequence<T: PartialEq>(items: &[T]) -> usize {
    // A palindrome is its own longest palindromic subsequence, so skip the table.
    if items.iter().eq(items.iter().rev()) {
        return items.len();
    }
    let n = items.len();
    // `next` holds the table row for start index i + 1, where entry j is the answer
    // for items[i + 1..=j]. `current` is the row being built for start index i.
    let mut next = vec![0usize; n];
    let mut current = vec![0usize; n];
    for i in (0..n).rev() {
        current[i] = 1;
        for j in i + 1..n {
            current[j] = if items[i] == items[j] {
                next[j - 1] + 2
            } else {
                current[j - 1].max(next[j])
            };
        }
        std::mem::swap(&mut current, &mut next);
    }
    next.last().copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_single() {
        let empty: [u8; 0] = [];
        assert_eq!(longest_palindromic_subsequence(&empty), 0);
        assert_eq!(longest_palindromic_subsequence(b"x"), 1);
    }

    #[test]
    fn classic_strings() {
        assert_eq!(longest_palindromic_subsequence(b"bbbab"), 4);
        assert_eq!(longest_palindromic_subsequence(b"cbbd"), 2);
        assert_eq!(longest_palindromic_subsequence(b"character"), 5);
    }

    #[test]
    fn all_distinct_items_give_one() {
        assert_eq!(longest_palindromic_subsequence(b"abc"), 1);
    }

    #[test]
    fn works_on_non_byte_items() {
        let items = [1, 2, 1, 3, 2, 1];
        assert_eq!(longest_palindromic_subsequence(&items), 5);
    }

    #[test]
    fn palindrome_input_is_fully_kept() {
        assert_eq!(longest_palindromic_subsequence(b"racecar"), 7);
        assert_eq!(longest_palindromic_subsequence(&[1, 2, 3, 2, 1]), 5);
        assert_eq!(longest_palindromic_subsequence(&[7]), 1);
    }

    #[test]
    fn non_palindrome_still_uses_the_table() {
        // "abcba" with a trailing "x" is not a palindrome but keeps "abcba".
        assert_eq!(longest_palindromic_subsequence(b"abcbax"), 5);
    }
}
