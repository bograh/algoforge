//! Tree sort.

/// Sorts a slice in ascending order by inserting it into a binary search tree.
pub fn tree_sort<T: Ord>(data: &mut [T]) {
    let order = tree_order(data.len(), |a, b| data[a] < data[b]);
    apply_order(data, &order);
}

/// A binary search tree node. `index` refers to an element of the input.
struct Node {
    index: usize,
    left: Option<usize>,
    right: Option<usize>,
}

/// Builds a binary search tree over `0..len` and returns the indices in in-order.
///
/// `less(a, b)` reports whether element `a` sorts before element `b`. Equal
/// elements go to the right, so an in-order walk keeps their input order.
fn tree_order<F>(len: usize, less: F) -> Vec<usize>
where
    F: Fn(usize, usize) -> bool,
{
    let mut nodes: Vec<Node> = Vec::with_capacity(len);
    let mut root: Option<usize> = None;
    for i in 0..len {
        let new = nodes.len();
        nodes.push(Node {
            index: i,
            left: None,
            right: None,
        });
        let mut cur = match root {
            None => {
                root = Some(new);
                continue;
            }
            Some(r) => r,
        };
        loop {
            let go_left = less(i, nodes[cur].index);
            let child = if go_left {
                &mut nodes[cur].left
            } else {
                &mut nodes[cur].right
            };
            match *child {
                Some(next) => cur = next,
                None => {
                    *child = Some(new);
                    break;
                }
            }
        }
    }

    let mut order = Vec::with_capacity(len);
    let mut stack: Vec<usize> = Vec::new();
    let mut cur = root;
    loop {
        while let Some(n) = cur {
            stack.push(n);
            cur = nodes[n].left;
        }
        let Some(n) = stack.pop() else { break };
        order.push(nodes[n].index);
        cur = nodes[n].right;
    }
    order
}

/// Rearranges `data` so that position `k` holds the element originally at `order[k]`.
fn apply_order<T>(data: &mut [T], order: &[usize]) {
    // at[i]: current position of the element that started at index i.
    let mut at: Vec<usize> = (0..data.len()).collect();
    // who[p]: original index of the element currently at position p.
    let mut who: Vec<usize> = (0..data.len()).collect();
    for (k, &want) in order.iter().enumerate() {
        let p = at[want];
        if p != k {
            data.swap(k, p);
            let moved = who[k];
            who[p] = moved;
            at[moved] = p;
            who[k] = want;
            at[want] = k;
        }
    }
}
