//! A* pathfinding on a rectangular grid.
//!
//! Best-first search that orders frontier cells by `g + h`, where `g` is the
//! cost so far and `h` is an estimate of the remaining cost. With a heuristic
//! that never overestimates (Manhattan distance for unit steps), the first time
//! the goal is popped its path is optimal. Stale heap entries are skipped.
//!
//! - Time: O(E log V) where E is the number of open cell adjacencies; the
//!   heuristic usually explores far fewer cells than Dijkstra
//! - Space: O(R * C) for the grid-sized cost and parent tables

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// A grid cell as `(row, column)`.
pub type Cell = (usize, usize);

/// A move as `(row delta, column delta, step cost)`.
type Move = (isize, isize, u32);

const CARDINAL: [Move; 4] = [(-1, 0, 1), (1, 0, 1), (0, -1, 1), (0, 1, 1)];

/// Returns a shortest 4-directional path from `start` to `goal`, both included.
///
/// `grid[r][c] == true` marks a blocked cell. Returns `None` if the grid is
/// ragged, an endpoint is out of bounds or blocked, or no path exists.
///
/// # Examples
///
/// ```
/// use algoforge::graph::a_star_grid::a_star_grid;
///
/// let grid = vec![vec![false, true, false], vec![false, false, false]];
/// let path = a_star_grid(&grid, (0, 0), (0, 2)).unwrap();
/// assert_eq!(path.first(), Some(&(0, 0)));
/// assert_eq!(path.last(), Some(&(0, 2)));
/// assert_eq!(path.len(), 5);
/// ```
pub fn a_star_grid(grid: &[Vec<bool>], start: Cell, goal: Cell) -> Option<Vec<Cell>> {
    search(grid, start, goal, &CARDINAL, manhattan).map(|(_, path)| path)
}

/// Manhattan distance, admissible for unit cardinal steps.
fn manhattan(a: Cell, b: Cell) -> u32 {
    (a.0.abs_diff(b.0) + a.1.abs_diff(b.1)) as u32
}

/// A* search. `heuristic` must never overestimate the remaining cost.
///
/// Returns the total cost and the path, or `None` if unreachable.
fn search(
    grid: &[Vec<bool>],
    start: Cell,
    goal: Cell,
    moves: &[Move],
    heuristic: fn(Cell, Cell) -> u32,
) -> Option<(u32, Vec<Cell>)> {
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);
    if grid.iter().any(|row| row.len() != cols) {
        return None;
    }
    let open = |(r, c): Cell| r < rows && c < cols && !grid[r][c];
    if !open(start) || !open(goal) {
        return None;
    }
    let index = |(r, c): Cell| r * cols + c;
    let mut best = vec![u32::MAX; rows * cols];
    let mut parent: Vec<Option<Cell>> = vec![None; rows * cols];
    let mut heap = BinaryHeap::new();
    best[index(start)] = 0;
    heap.push(Reverse((heuristic(start, goal), 0u32, start)));

    while let Some(Reverse((_, cost, cell))) = heap.pop() {
        if cell == goal {
            let mut path = vec![goal];
            let mut cur = goal;
            while let Some(prev) = parent[index(cur)] {
                path.push(prev);
                cur = prev;
            }
            path.reverse();
            return Some((cost, path));
        }
        if cost > best[index(cell)] {
            continue;
        }
        for &(dr, dc, step) in moves {
            let (Some(r), Some(c)) = (cell.0.checked_add_signed(dr), cell.1.checked_add_signed(dc))
            else {
                continue;
            };
            if !open((r, c)) {
                continue;
            }
            let next_cost = cost + step;
            if next_cost < best[index((r, c))] {
                best[index((r, c))] = next_cost;
                parent[index((r, c))] = Some(cell);
                heap.push(Reverse((
                    next_cost + heuristic((r, c), goal),
                    next_cost,
                    (r, c),
                )));
            }
        }
    }
    None
}

/// Returns the cheapest path allowing diagonal moves, with its integer cost.
///
/// Straight steps cost `10` and diagonal steps cost `14`, an integer
/// approximation of `1` and `sqrt(2)`. The octile heuristic keeps the search
/// admissible, so the returned path is optimal under these costs.
///
/// # Examples
///
/// ```
/// use algoforge::graph::a_star_grid::a_star_grid_octile;
///
/// let grid = vec![vec![false; 3]; 3];
/// let (cost, path) = a_star_grid_octile(&grid, (0, 0), (2, 2)).unwrap();
/// assert_eq!(cost, 28);
/// assert_eq!(path.len(), 3);
/// ```
pub fn a_star_grid_octile(grid: &[Vec<bool>], start: Cell, goal: Cell) -> Option<(u32, Vec<Cell>)> {
    search(grid, start, goal, &OCTILE_MOVES, octile)
}

const OCTILE_MOVES: [Move; 8] = [
    (-1, 0, 10),
    (1, 0, 10),
    (0, -1, 10),
    (0, 1, 10),
    (-1, -1, 14),
    (-1, 1, 14),
    (1, -1, 14),
    (1, 1, 14),
];

/// Octile distance: diagonal steps for the shorter axis, straight for the rest.
fn octile(a: Cell, b: Cell) -> u32 {
    let dr = a.0.abs_diff(b.0) as u32;
    let dc = a.1.abs_diff(b.1) as u32;
    let (lo, hi) = (dr.min(dc), dr.max(dc));
    14 * lo + 10 * (hi - lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_grid(rows: usize, cols: usize) -> Vec<Vec<bool>> {
        vec![vec![false; cols]; rows]
    }

    #[test]
    fn straight_path_in_open_grid() {
        let path = a_star_grid(&open_grid(1, 4), (0, 0), (0, 3)).unwrap();
        assert_eq!(path, vec![(0, 0), (0, 1), (0, 2), (0, 3)]);
    }

    #[test]
    fn path_length_matches_manhattan_distance() {
        let path = a_star_grid(&open_grid(4, 5), (0, 0), (3, 4)).unwrap();
        assert_eq!(path.len(), 3 + 4 + 1);
        assert_eq!(path.first(), Some(&(0, 0)));
        assert_eq!(path.last(), Some(&(3, 4)));
    }

    #[test]
    fn routes_around_walls() {
        // A wall in column 1 with a gap in the bottom row.
        let grid = vec![
            vec![false, true, false],
            vec![false, true, false],
            vec![false, false, false],
        ];
        let path = a_star_grid(&grid, (0, 0), (0, 2)).unwrap();
        assert!(path.len() > 3);
        assert!(path.iter().all(|&(r, c)| !grid[r][c]));
    }

    #[test]
    fn no_path_when_walled_off() {
        let grid = vec![vec![false, true, false]];
        assert_eq!(a_star_grid(&grid, (0, 0), (0, 2)), None);
    }

    #[test]
    fn blocked_or_out_of_bounds_endpoints_are_rejected() {
        let grid = vec![vec![true, false]];
        assert_eq!(a_star_grid(&grid, (0, 0), (0, 1)), None);
        assert_eq!(a_star_grid(&grid, (0, 1), (0, 5)), None);
    }

    #[test]
    fn ragged_grid_is_rejected() {
        let grid = vec![vec![false, false], vec![false]];
        assert_eq!(a_star_grid(&grid, (0, 0), (1, 0)), None);
    }

    #[test]
    fn octile_takes_diagonals_when_cheaper() {
        let grid = open_grid(3, 3);
        let (cost, path) = a_star_grid_octile(&grid, (0, 0), (2, 2)).unwrap();
        assert_eq!(cost, 28);
        assert_eq!(path, vec![(0, 0), (1, 1), (2, 2)]);
    }

    #[test]
    fn octile_cost_for_mixed_offsets() {
        let grid = open_grid(2, 4);
        let (cost, path) = a_star_grid_octile(&grid, (0, 0), (1, 3)).unwrap();
        assert_eq!(cost, 14 + 20);
        assert_eq!(path.len(), 4);
    }

    #[test]
    fn octile_respects_walls() {
        let grid = vec![vec![false, true], vec![false, true]];
        assert_eq!(a_star_grid_octile(&grid, (0, 0), (0, 1)), None);
    }
}
