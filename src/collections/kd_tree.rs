//! K-d tree.
//!
//! A static tree over two-dimensional points that answers nearest-neighbour and
//! rectangle queries without scanning every point. Each level splits the points
//! on one axis, alternating between x and y. The median point becomes the node
//! and the two halves become its children, so the tree is balanced by
//! construction. Median finding uses `select_nth_unstable_by`, so the build does
//! not need a full sort at every level.
//!
//! Nodes are stored in a `Vec` and refer to their children by index, so the
//! tree needs no pointers or `unsafe`. A query skips a whole subtree when the
//! splitting line shows that none of its points can qualify.
//!
//! - Build: O(n log n)
//! - `nearest` and `k_nearest`: O(log n) on typical inputs; a degenerate query
//!   can still visit every node
//! - `count_in_rect` and `report_in_rect`: O(sqrt(n) + k) on typical inputs for
//!   `k` reported points, plus O(k log k) to sort the report
//! - Space: O(n)
//! - Points are fixed after construction; there is no insert or remove

/// A static two-dimensional k-d tree over points.
///
/// Nodes live in an arena and refer to their children by index.
///
/// # Examples
///
/// ```
/// use algoforge::collections::kd_tree::KdTree;
///
/// let tree = KdTree::new(vec![[0.0, 0.0], [5.0, 5.0], [9.0, 1.0]]).unwrap();
/// assert_eq!(tree.len(), 3);
/// assert_eq!(tree.nearest([8.0, 2.0]), Some(2));
/// assert_eq!(tree.report_in_rect([-1.0, -1.0], [5.0, 5.0]), [0, 1]);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct KdTree {
    points: Vec<[f64; 2]>,
    nodes: Vec<Node>,
    root: Option<usize>,
}

/// A tree node. `point` indexes the original point list.
#[derive(Debug, Clone, PartialEq)]
struct Node {
    point: usize,
    axis: usize,
    left: Option<usize>,
    right: Option<usize>,
}

impl KdTree {
    /// Builds a tree from `points`, which keep their input order as indices.
    ///
    /// Returns `None` if any coordinate is NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::kd_tree::KdTree;
    ///
    /// assert!(KdTree::new(vec![[f64::NAN, 0.0]]).is_none());
    /// let empty = KdTree::new(Vec::new()).unwrap();
    /// assert!(empty.is_empty());
    /// ```
    pub fn new(points: Vec<[f64; 2]>) -> Option<Self> {
        if points.iter().any(|&p| has_nan(p)) {
            return None;
        }
        let mut indices: Vec<usize> = (0..points.len()).collect();
        let mut nodes = Vec::with_capacity(points.len());
        let root = build(&points, &mut indices, 0, &mut nodes);
        Some(Self {
            points,
            nodes,
            root,
        })
    }

    /// Returns the number of points in the tree.
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Returns `true` if the tree holds no points.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Returns the index of the point closest to `query`, or `None` if the tree is empty.
    ///
    /// Ties go to the point found first. Returns `None` if `query` contains NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::kd_tree::KdTree;
    ///
    /// let tree = KdTree::new(vec![[0.0, 0.0], [10.0, 10.0]]).unwrap();
    /// assert_eq!(tree.nearest([9.0, 8.0]), Some(1));
    /// ```
    pub fn nearest(&self, query: [f64; 2]) -> Option<usize> {
        if has_nan(query) {
            return None;
        }
        let mut best = None;
        self.search_nearest(self.root, query, &mut best);
        best.map(|(_, index)| index)
    }

    /// Returns the indices of the `k` points closest to `query`, nearest first.
    ///
    /// Returns fewer than `k` indices if the tree holds fewer points, and an
    /// empty list if `k` is zero or `query` contains NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::kd_tree::KdTree;
    ///
    /// let tree = KdTree::new(vec![[0.0, 0.0], [4.0, 0.0], [9.0, 0.0]]).unwrap();
    /// assert_eq!(tree.k_nearest([3.0, 0.0], 2), [1, 0]);
    /// ```
    pub fn k_nearest(&self, query: [f64; 2], k: usize) -> Vec<usize> {
        if k == 0 || has_nan(query) {
            return Vec::new();
        }
        // Kept sorted by distance, with at most `k` entries.
        let mut best: Vec<(f64, usize)> = Vec::with_capacity(k + 1);
        self.search_k_nearest(self.root, query, k, &mut best);
        best.into_iter().map(|(_, index)| index).collect()
    }

    /// Returns how many points lie inside the closed rectangle from `min` to `max`.
    pub fn count_in_rect(&self, min: [f64; 2], max: [f64; 2]) -> usize {
        let mut count = 0;
        self.visit_rect(self.root, min, max, &mut |_| count += 1);
        count
    }

    /// Returns the indices of all points inside the closed rectangle, in ascending order.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::collections::kd_tree::KdTree;
    ///
    /// let tree = KdTree::new(vec![[1.0, 1.0], [7.0, 7.0], [2.0, 2.0]]).unwrap();
    /// assert_eq!(tree.report_in_rect([0.0, 0.0], [2.0, 2.0]), [0, 2]);
    /// assert_eq!(tree.count_in_rect([0.0, 0.0], [10.0, 10.0]), 3);
    /// ```
    pub fn report_in_rect(&self, min: [f64; 2], max: [f64; 2]) -> Vec<usize> {
        let mut found = Vec::new();
        self.visit_rect(self.root, min, max, &mut |index| found.push(index));
        found.sort_unstable();
        found
    }

    /// Recursively updates `best` with the nearest point under `node`.
    ///
    /// The far side of a split is searched only when the splitting line is
    /// closer to `query` than the best distance found so far.
    fn search_nearest(
        &self,
        node: Option<usize>,
        query: [f64; 2],
        best: &mut Option<(f64, usize)>,
    ) {
        let Some(id) = node else { return };
        let current = &self.nodes[id];
        let point = self.points[current.point];
        let dist = dist_sq(point, query);
        let closer = match *best {
            Some((best_dist, _)) => dist < best_dist,
            None => true,
        };
        if closer {
            *best = Some((dist, current.point));
        }
        let diff = query[current.axis] - point[current.axis];
        let (near, far) = if diff < 0.0 {
            (current.left, current.right)
        } else {
            (current.right, current.left)
        };
        self.search_nearest(near, query, best);
        let may_hide_closer = match *best {
            Some((best_dist, _)) => diff * diff < best_dist,
            None => true,
        };
        if may_hide_closer {
            self.search_nearest(far, query, best);
        }
    }

    /// Recursively keeps the `k` closest points under `node` in `best`.
    fn search_k_nearest(
        &self,
        node: Option<usize>,
        query: [f64; 2],
        k: usize,
        best: &mut Vec<(f64, usize)>,
    ) {
        let Some(id) = node else { return };
        let current = &self.nodes[id];
        let point = self.points[current.point];
        let dist = dist_sq(point, query);
        if best.len() < k || dist < best[best.len() - 1].0 {
            let pos = best.partition_point(|&(d, _)| d <= dist);
            best.insert(pos, (dist, current.point));
            best.truncate(k);
        }
        let diff = query[current.axis] - point[current.axis];
        let (near, far) = if diff < 0.0 {
            (current.left, current.right)
        } else {
            (current.right, current.left)
        };
        self.search_k_nearest(near, query, k, best);
        if best.len() < k || diff * diff < best[best.len() - 1].0 {
            self.search_k_nearest(far, query, k, best);
        }
    }

    /// Calls `visit` with the index of every point inside the closed rectangle.
    fn visit_rect<F: FnMut(usize)>(
        &self,
        node: Option<usize>,
        min: [f64; 2],
        max: [f64; 2],
        visit: &mut F,
    ) {
        let Some(id) = node else { return };
        let current = &self.nodes[id];
        let point = self.points[current.point];
        if (0..2).all(|k| min[k] <= point[k] && point[k] <= max[k]) {
            visit(current.point);
        }
        // Left holds coordinates <= the split value, right holds coordinates >= it.
        let axis = current.axis;
        if min[axis] <= point[axis] {
            self.visit_rect(current.left, min, max, visit);
        }
        if max[axis] >= point[axis] {
            self.visit_rect(current.right, min, max, visit);
        }
    }
}

/// Builds the subtree for `indices`, splitting on alternating axes at the median.
///
/// Returns the arena index of the subtree root, or `None` for an empty slice.
fn build(
    points: &[[f64; 2]],
    indices: &mut [usize],
    depth: usize,
    nodes: &mut Vec<Node>,
) -> Option<usize> {
    if indices.is_empty() {
        return None;
    }
    let axis = depth % 2;
    let mid = indices.len() / 2;
    indices.select_nth_unstable_by(mid, |&a, &b| points[a][axis].total_cmp(&points[b][axis]));
    let point = indices[mid];
    let (left_indices, right_indices) = indices.split_at_mut(mid);
    let left = build(points, left_indices, depth + 1, nodes);
    let right = build(points, &mut right_indices[1..], depth + 1, nodes);
    nodes.push(Node {
        point,
        axis,
        left,
        right,
    });
    Some(nodes.len() - 1)
}

fn has_nan(point: [f64; 2]) -> bool {
    point[0].is_nan() || point[1].is_nan()
}

fn dist_sq(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic xorshift64 coordinates in `[0, 100)`, with one decimal place.
    fn random_points(count: usize, seed: u64) -> Vec<[f64; 2]> {
        let mut state = seed;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % 1_000) as f64 / 10.0
        };
        (0..count).map(|_| [next(), next()]).collect()
    }

    fn brute_nearest_dist(points: &[[f64; 2]], query: [f64; 2]) -> f64 {
        points
            .iter()
            .map(|&p| dist_sq(p, query))
            .fold(f64::INFINITY, f64::min)
    }

    fn inside(point: [f64; 2], min: [f64; 2], max: [f64; 2]) -> bool {
        (0..2).all(|k| min[k] <= point[k] && point[k] <= max[k])
    }

    #[test]
    fn empty_tree_answers_queries_with_nothing() {
        let tree = KdTree::new(Vec::new()).unwrap();
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.nearest([0.0, 0.0]), None);
        assert_eq!(tree.count_in_rect([0.0, 0.0], [1.0, 1.0]), 0);
        assert!(tree.report_in_rect([0.0, 0.0], [1.0, 1.0]).is_empty());
    }

    #[test]
    fn rejects_nan_coordinates_and_queries() {
        assert!(KdTree::new(vec![[1.0, f64::NAN]]).is_none());
        let tree = KdTree::new(vec![[1.0, 2.0]]).unwrap();
        assert_eq!(tree.nearest([f64::NAN, 0.0]), None);
    }

    #[test]
    fn nearest_returns_index_into_the_input() {
        let tree = KdTree::new(vec![[0.0, 0.0], [10.0, 10.0], [5.0, 5.0]]).unwrap();
        assert_eq!(tree.len(), 3);
        assert_eq!(tree.nearest([9.0, 9.0]), Some(1));
        assert_eq!(tree.nearest([4.0, 6.0]), Some(2));
        assert_eq!(tree.nearest([-3.0, -1.0]), Some(0));
    }

    #[test]
    fn nearest_matches_brute_force_on_random_points() {
        let points = random_points(300, 0x9E37_79B9_7F4A_7C15);
        let tree = KdTree::new(points.clone()).unwrap();
        let queries = random_points(100, 0x2545_F491_4F6C_DD1D);
        for query in queries {
            let index = tree.nearest(query).unwrap();
            assert_eq!(
                dist_sq(points[index], query),
                brute_nearest_dist(&points, query)
            );
        }
    }

    #[test]
    fn rectangle_queries_match_brute_force() {
        let points = random_points(300, 0xDEAD_BEEF_1234_5678);
        let tree = KdTree::new(points.clone()).unwrap();
        let (min, max) = ([20.0, 20.0], [60.0, 70.0]);
        let expected: Vec<usize> = (0..points.len())
            .filter(|&i| inside(points[i], min, max))
            .collect();
        assert_eq!(tree.report_in_rect(min, max), expected);
        assert_eq!(tree.count_in_rect(min, max), expected.len());
    }

    #[test]
    fn rectangle_bounds_are_inclusive() {
        let tree = KdTree::new(vec![[1.0, 1.0], [2.0, 2.0], [3.0, 3.0]]).unwrap();
        assert_eq!(tree.report_in_rect([1.0, 1.0], [2.0, 2.0]), [0, 1]);
        assert_eq!(tree.count_in_rect([1.0, 1.0], [2.0, 2.0]), 2);
    }

    #[test]
    fn k_nearest_matches_brute_force_distances() {
        let points = random_points(300, 0x9E37_79B9_7F4A_7C15);
        let tree = KdTree::new(points.clone()).unwrap();
        for query in random_points(40, 0x2545_F491_4F6C_DD1D) {
            let found = tree.k_nearest(query, 5);
            let mut all: Vec<f64> = points.iter().map(|&p| dist_sq(p, query)).collect();
            all.sort_by(f64::total_cmp);
            all.truncate(5);
            let got: Vec<f64> = found.iter().map(|&i| dist_sq(points[i], query)).collect();
            assert_eq!(got, all);
        }
    }

    #[test]
    fn k_nearest_handles_small_k_and_short_trees() {
        let tree = KdTree::new(vec![[0.0, 0.0], [4.0, 0.0]]).unwrap();
        assert!(tree.k_nearest([1.0, 0.0], 0).is_empty());
        assert_eq!(tree.k_nearest([1.0, 0.0], 5), [0, 1]);
        assert_eq!(tree.k_nearest([3.0, 0.0], 1), [1]);
        assert!(tree.k_nearest([f64::NAN, 0.0], 2).is_empty());
    }
}
