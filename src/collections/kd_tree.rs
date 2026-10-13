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
    pub fn new(_points: Vec<[f64; 2]>) -> Option<Self> {
        todo!()
    }

    /// Returns the number of points in the tree.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Returns `true` if the tree holds no points.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns the index of the point closest to `query`, or `None` if the tree is empty.
    ///
    /// Ties go to the point found first. Returns `None` if `query` contains NaN.
    pub fn nearest(&self, _query: [f64; 2]) -> Option<usize> {
        todo!()
    }

    /// Returns how many points lie inside the closed rectangle from `min` to `max`.
    pub fn count_in_rect(&self, _min: [f64; 2], _max: [f64; 2]) -> usize {
        todo!()
    }

    /// Returns the indices of all points inside the closed rectangle, in ascending order.
    pub fn report_in_rect(&self, _min: [f64; 2], _max: [f64; 2]) -> Vec<usize> {
        todo!()
    }
}
