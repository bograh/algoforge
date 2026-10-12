//! A* pathfinding on a rectangular grid.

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
