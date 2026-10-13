//! Tree sort.
//!
//! Every element is inserted into an unbalanced binary search tree, then an
//! in-order traversal reads the elements back in ascending order. Nodes live in
//! a single `Vec` and refer to each other by index, so the input is never cloned.
//! Equal elements are inserted to the right, which keeps the sort stable.
//!
//! - Time: O(n log n) average, O(n^2) worst (for example on sorted input)
//! - Space: O(n) for the tree
//! - Stable: yes

/// Sorts a slice in ascending order by inserting it into a binary search tree.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::tree_sort::tree_sort;
///
/// let mut v = vec![4, 1, 3, 2];
/// tree_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub fn tree_sort<T: Ord>(data: &mut [T]) {
    let order = tree_order(data.len(), |a, b| data[a] < data[b]);
    apply_order(data, &order);
}

/// Sorts a slice in ascending order by a key extracted from each element.
///
/// Keys are computed once per element. Elements with equal keys keep their order.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::tree_sort::tree_sort_by_key;
///
/// let mut words = vec!["pear", "fig", "banana"];
/// tree_sort_by_key(&mut words, |w| w.len());
/// assert_eq!(words, ["fig", "pear", "banana"]);
/// ```
pub fn tree_sort_by_key<T, K, F>(data: &mut [T], mut key: F)
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    let keys: Vec<K> = data.iter().map(&mut key).collect();
    let order = tree_order(data.len(), |a, b| keys[a] < keys[b]);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed >> 33
    }

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        tree_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        tree_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_with_duplicates() {
        let mut v = vec![6, 2, 9, 2, 6, 0];
        tree_sort(&mut v);
        assert_eq!(v, [0, 2, 2, 6, 6, 9]);
    }

    #[test]
    fn sorts_reversed_and_already_sorted() {
        let mut rev: Vec<i32> = (0..40).rev().collect();
        tree_sort(&mut rev);
        assert_eq!(rev, (0..40).collect::<Vec<_>>());
        let mut sorted: Vec<i32> = (0..40).collect();
        tree_sort(&mut sorted);
        assert_eq!(sorted, (0..40).collect::<Vec<_>>());
    }

    #[test]
    fn sorts_strings() {
        let mut v = vec!["lime", "fig", "date", "apple"];
        tree_sort(&mut v);
        assert_eq!(v, ["apple", "date", "fig", "lime"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut seed = 7;
        let mut v: Vec<u32> = (0..500).map(|_| (lcg(&mut seed) % 1000) as u32).collect();
        let mut expected = v.clone();
        expected.sort();
        tree_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn by_key_is_stable() {
        let mut v = vec![(2, 'a'), (1, 'b'), (2, 'c'), (1, 'd')];
        tree_sort_by_key(&mut v, |p| p.0);
        assert_eq!(v, [(1, 'b'), (1, 'd'), (2, 'a'), (2, 'c')]);
    }

    #[test]
    fn by_key_sorts_descending_with_reversed_key() {
        let mut v = vec![3, 9, 1];
        tree_sort_by_key(&mut v, |x| std::cmp::Reverse(*x));
        assert_eq!(v, [9, 3, 1]);
    }
}
