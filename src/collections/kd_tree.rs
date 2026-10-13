//! K-d tree.

/// A static two-dimensional k-d tree over points.
///
/// Nodes live in an arena and refer to their children by index.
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
    pub fn nearest(&self, query: [f64; 2]) -> Option<usize> {
        if has_nan(query) {
            return None;
        }
        let mut best = None;
        self.search_nearest(self.root, query, &mut best);
        best.map(|(_, index)| index)
    }

    /// Returns how many points lie inside the closed rectangle from `min` to `max`.
    pub fn count_in_rect(&self, min: [f64; 2], max: [f64; 2]) -> usize {
        let mut count = 0;
        self.visit_rect(self.root, min, max, &mut |_| count += 1);
        count
    }

    /// Returns the indices of all points inside the closed rectangle, in ascending order.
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
