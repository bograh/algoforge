//! Matrix chain multiplication.

/// Returns the fewest scalar multiplications needed to multiply the chain.
///
/// `dims` lists the dimensions so that matrix `i` has size `dims[i] x dims[i + 1]`.
/// Chains of zero or one matrix cost nothing.
pub fn matrix_chain_min_cost(_dims: &[u64]) -> u64 {
    todo!()
}

/// Like [`matrix_chain_min_cost`], but also returns the optimal parenthesization
/// with matrices named `A1`, `A2`, and so on.
pub fn matrix_chain_parenthesization(_dims: &[u64]) -> (u64, String) {
    todo!()
}
