//! 2-SAT: satisfiability of CNF formulas with two literals per clause.
//!
//! Every clause `a OR b` gives two implications, `NOT a -> b` and
//! `NOT b -> a`. Build a directed graph with a node for each literal, then find
//! its strongly connected components. The formula is unsatisfiable exactly when
//! some variable shares a component with its negation. Otherwise, setting each
//! variable to whichever literal comes later in topological order gives a
//! model.
//!
//! - Time: O(n + m), where `n` is the number of variables and `m` the number of
//!   clauses
//! - Space: O(n + m) for the implication graph and its reverse
//!
//! Strongly connected components are found by Kosaraju's algorithm with
//! explicit stacks, so large formulas do not overflow the call stack.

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
///
/// # Examples
///
/// ```
/// use algoforge::graph::two_sat::two_sat;
///
/// // (x1 or x2) and (not x2 or x3) and (not x1 or x3)
/// let clauses = [(1, 2), (-2, 3), (-1, 3)];
/// let a = two_sat(3, &clauses).unwrap().unwrap();
/// assert!(a[2], "x3 is forced by the last two clauses");
/// ```
///
/// A contradiction has no model:
///
/// ```
/// use algoforge::graph::two_sat::two_sat;
///
/// assert_eq!(two_sat(1, &[(1, 1), (-1, -1)]), Ok(None));
/// ```
pub fn two_sat(num_vars: usize, clauses: &[(i64, i64)]) -> Result<Option<Vec<bool>>, TwoSatError> {
    let nodes = 2 * num_vars;
    let mut graph = vec![Vec::new(); nodes];
    let mut reverse = vec![Vec::new(); nodes];
    for &(a, b) in clauses {
        let (na, nb) = (literal_node(a, num_vars)?, literal_node(b, num_vars)?);
        // (a OR b) is the same as (NOT a -> b) and (NOT b -> a).
        add_edge(&mut graph, &mut reverse, na ^ 1, nb);
        add_edge(&mut graph, &mut reverse, nb ^ 1, na);
    }

    let comp = strongly_connected(&graph, &reverse);
    let mut assignment = Vec::with_capacity(num_vars);
    for v in 0..num_vars {
        let (pos, neg) = (comp[2 * v], comp[2 * v + 1]);
        if pos == neg {
            return Ok(None);
        }
        // Components are numbered in topological order, so the literal that
        // comes later must be the one set to true.
        assignment.push(pos > neg);
    }
    Ok(Some(assignment))
}

/// Returns `true` if `assignment` satisfies every clause.
///
/// Literals outside `1..=assignment.len()` never satisfy a clause, so a clause
/// that uses one is only satisfied by its other literal.
///
/// # Examples
///
/// ```
/// use algoforge::graph::two_sat::satisfies;
///
/// let clauses = [(1, -2), (2, 3)];
/// assert!(satisfies(&clauses, &[true, false, true]));
/// assert!(!satisfies(&clauses, &[false, true, false]));
/// ```
pub fn satisfies(clauses: &[(i64, i64)], assignment: &[bool]) -> bool {
    clauses
        .iter()
        .all(|&(a, b)| literal_true(a, assignment) || literal_true(b, assignment))
}

fn literal_true(lit: i64, assignment: &[bool]) -> bool {
    let var = lit.unsigned_abs();
    if lit == 0 || var > assignment.len() as u64 {
        return false;
    }
    let value = assignment[(var - 1) as usize];
    if lit > 0 {
        value
    } else {
        !value
    }
}

/// Node index of a literal: variable `v` is `2v` and its negation is `2v + 1`.
fn literal_node(lit: i64, num_vars: usize) -> Result<usize, TwoSatError> {
    let var = lit.unsigned_abs();
    if lit == 0 || var > num_vars as u64 {
        return Err(TwoSatError::InvalidLiteral(lit));
    }
    let v = (var - 1) as usize;
    Ok(if lit > 0 { 2 * v } else { 2 * v + 1 })
}

fn add_edge(graph: &mut [Vec<usize>], reverse: &mut [Vec<usize>], from: usize, to: usize) {
    graph[from].push(to);
    reverse[to].push(from);
}

/// Kosaraju's algorithm with explicit stacks. Returns a component id for every
/// node, with ids increasing in topological order of `graph`.
fn strongly_connected(graph: &[Vec<usize>], reverse: &[Vec<usize>]) -> Vec<usize> {
    let n = graph.len();

    // First pass: record nodes in the order their DFS finishes.
    let mut seen = vec![false; n];
    let mut finish_order = Vec::with_capacity(n);
    for start in 0..n {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        // Each frame is (node, index of the next edge to try).
        let mut stack = vec![(start, 0usize)];
        while let Some(&(u, i)) = stack.last() {
            if i < graph[u].len() {
                if let Some(top) = stack.last_mut() {
                    top.1 += 1;
                }
                let v = graph[u][i];
                if !seen[v] {
                    seen[v] = true;
                    stack.push((v, 0));
                }
            } else {
                finish_order.push(u);
                stack.pop();
            }
        }
    }

    // Second pass: sweep the reversed graph in decreasing finish time.
    let mut comp = vec![usize::MAX; n];
    let mut next_id = 0;
    for &start in finish_order.iter().rev() {
        if comp[start] != usize::MAX {
            continue;
        }
        comp[start] = next_id;
        let mut stack = vec![start];
        while let Some(u) = stack.pop() {
            for &v in &reverse[u] {
                if comp[v] == usize::MAX {
                    comp[v] = next_id;
                    stack.push(v);
                }
            }
        }
        next_id += 1;
    }
    comp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Brute force over all assignments, used as the reference.
    fn brute_force_satisfiable(num_vars: usize, clauses: &[(i64, i64)]) -> bool {
        (0u32..(1 << num_vars)).any(|mask| {
            let assignment: Vec<bool> = (0..num_vars).map(|i| (mask >> i) & 1 == 1).collect();
            satisfies(clauses, &assignment)
        })
    }

    #[test]
    fn finds_forced_assignment() {
        // (x1 or x2) and (not x1 or x2) force x2; (not x2 or x3) forces x3.
        let clauses = [(1, 2), (-1, 2), (-2, 3)];
        let a = two_sat(3, &clauses).unwrap().unwrap();
        assert!(a[1] && a[2]);
        assert!(satisfies(&clauses, &a));
    }

    #[test]
    fn detects_unsatisfiable_pair() {
        assert_eq!(two_sat(1, &[(1, 1), (-1, -1)]), Ok(None));
    }

    #[test]
    fn empty_formula_is_satisfiable() {
        let a = two_sat(3, &[]).unwrap().unwrap();
        assert_eq!(a.len(), 3);
    }

    #[test]
    fn rejects_invalid_literals() {
        assert_eq!(two_sat(2, &[(0, 1)]), Err(TwoSatError::InvalidLiteral(0)));
        assert_eq!(two_sat(2, &[(1, 3)]), Err(TwoSatError::InvalidLiteral(3)));
        assert_eq!(two_sat(2, &[(-3, 1)]), Err(TwoSatError::InvalidLiteral(-3)));
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_formulas() {
        // Fixed-seed LCG keeps the formulas deterministic.
        let mut state: u64 = 0x1234_5678_9abc_def1;
        let mut next = move |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        for num_vars in 1..=5usize {
            for _ in 0..40 {
                let count = next(10) as usize;
                let clauses: Vec<(i64, i64)> = (0..count)
                    .map(|_| {
                        let mut lit = || {
                            let v = next(num_vars as u64) as i64 + 1;
                            if next(2) == 0 {
                                v
                            } else {
                                -v
                            }
                        };
                        (lit(), lit())
                    })
                    .collect();
                let expected = brute_force_satisfiable(num_vars, &clauses);
                match two_sat(num_vars, &clauses).unwrap() {
                    Some(a) => {
                        assert!(expected, "solver found a model for an unsat formula");
                        assert!(satisfies(&clauses, &a));
                    }
                    None => assert!(!expected, "solver missed a model"),
                }
            }
        }
    }

    #[test]
    fn satisfies_checks_every_clause() {
        let clauses = [(1, 2), (-1, 2)];
        assert!(satisfies(&clauses, &[false, true]));
        assert!(!satisfies(&clauses, &[true, false]));
        // A literal outside the assignment never satisfies a clause.
        assert!(!satisfies(&[(5, -1)], &[true]));
        assert!(satisfies(&[(5, -2)], &[true, false]));
    }
}
