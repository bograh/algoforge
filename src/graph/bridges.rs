//! Bridges of an undirected graph.

/// Marks a vertex that has not been discovered yet, or a missing parent edge.
const UNSEEN: usize = usize::MAX;

/// Returns the indices of bridge edges: edges whose removal disconnects their
/// endpoints.
///
/// `edges` lists undirected `(u, v)` pairs; parallel edges are distinct edges.
/// Returns `None` if an endpoint is out of range.
pub fn bridges(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let adj = incidence(n, edges)?;
    let mut disc = vec![UNSEEN; n];
    let mut low = vec![0; n];
    let mut timer = 0;
    let mut found = Vec::new();
    for root in 0..n {
        if disc[root] != UNSEEN {
            continue;
        }
        disc[root] = timer;
        low[root] = timer;
        timer += 1;
        // Stack entries are (vertex, parent edge id, next incidence index).
        let mut stack = vec![(root, UNSEEN, 0usize)];
        while let Some((v, parent_edge, i)) = stack.pop() {
            if let Some(&(to, eid)) = adj[v].get(i) {
                stack.push((v, parent_edge, i + 1));
                if eid == parent_edge {
                    continue;
                }
                if disc[to] == UNSEEN {
                    disc[to] = timer;
                    low[to] = timer;
                    timer += 1;
                    stack.push((to, eid, 0));
                } else {
                    low[v] = low[v].min(disc[to]);
                }
            } else if let Some(&(parent, _, _)) = stack.last() {
                low[parent] = low[parent].min(low[v]);
                if low[v] > disc[parent] {
                    found.push(parent_edge);
                }
            }
        }
    }
    found.sort_unstable();
    Some(found)
}

/// Builds `(neighbour, edge id)` lists for each vertex.
fn incidence(n: usize, edges: &[(usize, usize)]) -> Option<Vec<Vec<(usize, usize)>>> {
    let mut adj = vec![Vec::new(); n];
    for (id, &(u, v)) in edges.iter().enumerate() {
        if u >= n || v >= n {
            return None;
        }
        adj[u].push((v, id));
        adj[v].push((u, id));
    }
    Some(adj)
}
