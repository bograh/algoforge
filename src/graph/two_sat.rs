//! 2-SAT: satisfiability of CNF formulas with two literals per clause.

/// Returned when a clause refers to a literal that is not a variable of the formula.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TwoSatError {
    /// The literal is zero or names a variable beyond `num_vars`.
    InvalidLiteral(i64),
}

/// Decides a 2-SAT formula over `num_vars` variables.
///
/// Literals use the DIMACS convention: `k` means variable `k` is true and `-k`
/// means it is false, for `1 <= k <= num_vars`. Each clause `(a, b)` requires
/// `a OR b`.
///
/// Returns `Ok(Some(assignment))` where `assignment[i]` is the value of variable
/// `i + 1`, `Ok(None)` if the formula is unsatisfiable, and an error for an
/// invalid literal.
pub fn two_sat(
    _num_vars: usize,
    _clauses: &[(i64, i64)],
) -> Result<Option<Vec<bool>>, TwoSatError> {
    todo!()
}
