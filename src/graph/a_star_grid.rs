//! A* pathfinding on a rectangular grid.

/// A grid cell as `(row, column)`.
pub type Cell = (usize, usize);

/// Returns a shortest 4-directional path from `start` to `goal`, both included.
///
/// `grid[r][c] == true` marks a blocked cell. Returns `None` if the grid is
/// ragged, an endpoint is out of bounds or blocked, or no path exists.
pub fn a_star_grid(_grid: &[Vec<bool>], _start: Cell, _goal: Cell) -> Option<Vec<Cell>> {
    todo!()
}
