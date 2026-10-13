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
