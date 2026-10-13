//! Boolean parenthesization.

/// Returns how many ways the expression `expr` can be parenthesized so it evaluates to `true`.
///
/// `expr` alternates operands (`T` or `F`) and operators (`&`, `|` or `^`), starting and
/// ending with an operand. Returns `None` if the expression is malformed.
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
                let total = (lt + lf) * (rt + rf);
                let (tt, ff) = match operators[k] {
                    b'&' => {
                        let tt = lt * rt;
                        (tt, total - tt)
                    }
                    b'|' => {
                        let ff = lf * rf;
                        (total - ff, ff)
                    }
                    // '^' is the only operator left after parsing.
                    _ => {
                        let tt = lt * rf + lf * rt;
                        (tt, total - tt)
                    }
                };
                true_ways[i][j] += tt;
                false_ways[i][j] += ff;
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
