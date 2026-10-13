//! Boolean parenthesization.
//!
//! Given a boolean expression with no fixed grouping, count the parenthesizations
//! that evaluate to `true`. For every sub-range of operands the table stores how
//! many groupings give `true` and how many give `false`. Splitting a range at each
//! operator combines the two halves, and the operator decides which combinations
//! are true. Each pair of counts sums to the total number of groupings.
//!
//! - Time: O(n^3) for `n` operands
//! - Space: O(n^2)
/// Returns how many ways the expression `expr` can be parenthesized so it evaluates to `true`.
///
/// `expr` alternates operands (`T` or `F`) and operators (`&`, `|` or `^`), starting and
/// ending with an operand. Returns `None` if the expression is malformed, or if an
/// intermediate count does not fit in a `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::boolean_parenthesization::count_true;
///
/// // (T^F)|F and T^(F|F) are both true.
/// assert_eq!(count_true("T^F|F"), Some(2));
/// assert_eq!(count_true("T&F"), Some(0));
/// ```
pub fn count_true(expr: &str) -> Option<u64> {
    let (operands, operators) = parse(expr)?;
    let n = operands.len();
    // true_ways[i][j] and false_ways[i][j] count the parenthesizations of operands i..=j
    // that evaluate to true and to false.
    let mut true_ways = vec![vec![0u64; n]; n];
    let mut false_ways = vec![vec![0u64; n]; n];
    for (i, &bit) in operands.iter().enumerate() {
        true_ways[i][i] = u64::from(bit);
        false_ways[i][i] = u64::from(!bit);
    }
    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            // Split at k: the left block is i..=k and the right block is k+1..=j.
            for k in i..j {
                let (lt, lf) = (true_ways[i][k], false_ways[i][k]);
                let (rt, rf) = (true_ways[k + 1][j], false_ways[k + 1][j]);
                let total = lt.checked_add(lf)?.checked_mul(rt.checked_add(rf)?)?;
                let (tt, ff) = match operators[k] {
                    b'&' => {
                        let tt = lt.checked_mul(rt)?;
                        (tt, total.checked_sub(tt)?)
                    }
                    b'|' => {
                        let ff = lf.checked_mul(rf)?;
                        (total.checked_sub(ff)?, ff)
                    }
                    // '^' is the only operator left after parsing.
                    _ => {
                        let tt = lt.checked_mul(rf)?.checked_add(lf.checked_mul(rt)?)?;
                        (tt, total.checked_sub(tt)?)
                    }
                };
                true_ways[i][j] = true_ways[i][j].checked_add(tt)?;
                false_ways[i][j] = false_ways[i][j].checked_add(ff)?;
            }
        }
    }
    Some(true_ways[0][n - 1])
}

/// Splits `expr` into operand flags and operator bytes, or returns `None` if malformed.
fn parse(expr: &str) -> Option<(Vec<bool>, Vec<u8>)> {
    let bytes = expr.as_bytes();
    if bytes.is_empty() || bytes.len() % 2 == 0 {
        return None;
    }
    let mut operands = Vec::with_capacity(bytes.len() / 2 + 1);
    let mut operators = Vec::with_capacity(bytes.len() / 2);
    for (i, &byte) in bytes.iter().enumerate() {
        if i % 2 == 0 {
            operands.push(match byte {
                b'T' => true,
                b'F' => false,
                _ => return None,
            });
        } else {
            match byte {
                b'&' | b'|' | b'^' => operators.push(byte),
                _ => return None,
            }
        }
    }
    Some((operands, operators))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_operand() {
        assert_eq!(count_true("T"), Some(1));
        assert_eq!(count_true("F"), Some(0));
    }

    #[test]
    fn single_operator() {
        assert_eq!(count_true("T&F"), Some(0));
        assert_eq!(count_true("T|F"), Some(1));
        assert_eq!(count_true("T^F"), Some(1));
        assert_eq!(count_true("T^T"), Some(0));
    }

    #[test]
    fn two_parenthesizations_can_both_be_true() {
        // (T|F)&T and T|(F&T) are both true.
        assert_eq!(count_true("T|F&T"), Some(2));
    }

    #[test]
    fn classic_example() {
        // (T^F)|F and T^(F|F) are both true.
        assert_eq!(count_true("T^F|F"), Some(2));
    }

    #[test]
    fn malformed_input_is_rejected() {
        assert_eq!(count_true(""), None);
        assert_eq!(count_true("T&"), None);
        assert_eq!(count_true("T&X"), None);
        assert_eq!(count_true("T T"), None);
        assert_eq!(count_true("T&&F"), None);
    }

    #[test]
    fn all_false_and_chain() {
        assert_eq!(count_true("F&F&F"), Some(0));
    }

    #[test]
    fn counts_every_parenthesization_of_an_or_chain() {
        // Every parenthesization of 20 true operands joined by | is true, and there are
        // Catalan(19) of them.
        let expr = format!("T{}", "|T".repeat(19));
        assert_eq!(count_true(&expr), Some(1_767_263_190));
    }

    #[test]
    fn overflow_is_reported_as_none() {
        // Catalan(37) is larger than u64::MAX.
        let expr = format!("T{}", "|T".repeat(37));
        assert_eq!(count_true(&expr), None);
    }
}
