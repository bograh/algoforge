//! Box stacking.
//!
//! Each box can be turned so that any of its three faces is the base, which gives
//! three (base, height) choices per box. Sorting all orientations by base area and
//! then running a longest-chain DP finds the tallest stack: a box may only rest on
//! one whose base is strictly larger in both dimensions.
//!
//! - Time: O(k^2) for `k = 3 * boxes` orientations, after an O(k log k) sort
//! - Space: O(k)
/// Returns the greatest total height of a stack of boxes that may be rotated freely.
///
/// Each box is given as its three side lengths. A box may only sit on another box whose
/// base is larger in both dimensions. Boxes with a zero side have no volume and are ignored.
///
/// # Examples
///
/// ```
/// use algoforge::dp::box_stacking::max_stack_height;
///
/// // (1, 2, 3) rests on (4, 5, 6) with its 2 x 3 face down: 6 + 3 = 9.
/// assert_eq!(max_stack_height(&[(1, 2, 3), (4, 5, 6)]), 9);
/// assert_eq!(max_stack_height(&[]), 0);
/// ```
pub fn max_stack_height(boxes: &[(u64, u64, u64)]) -> u64 {
    // Each box has three orientations, stored as (base short side, base long side, height,
    // box index) so that a box is never stacked on one of its own orientations.
    let mut orientations: Vec<(u64, u64, u64, usize)> = boxes
        .iter()
        .enumerate()
        .filter(|(_, b)| b.0 > 0 && b.1 > 0 && b.2 > 0)
        .flat_map(|(index, &(x, y, z))| {
            [
                (x.min(y), x.max(y), z, index),
                (x.min(z), x.max(z), y, index),
                (y.min(z), y.max(z), x, index),
            ]
        })
        .collect();
    // A box can only rest on one with a strictly larger base, so sorting by base area
    // (largest first) puts every possible supporting box before the box it supports.
    orientations.sort_by_key(|&(a, b, _, _)| std::cmp::Reverse(a * b));

    // best[i] is the tallest stack whose top box is orientation i.
    let mut best: Vec<u64> = orientations.iter().map(|o| o.2).collect();
    for i in 0..orientations.len() {
        for j in 0..i {
            let (below, above) = (orientations[j], orientations[i]);
            if below.3 != above.3 && below.0 > above.0 && below.1 > above.1 {
                best[i] = best[i].max(best[j] + above.2);
            }
        }
    }
    best.into_iter().max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_has_no_height() {
        assert_eq!(max_stack_height(&[]), 0);
    }

    #[test]
    fn single_box_uses_its_tallest_orientation() {
        // Base 2 x 3 with height 4 is the tallest orientation.
        assert_eq!(max_stack_height(&[(2, 3, 4)]), 4);
    }

    #[test]
    fn identical_boxes_cannot_stack() {
        assert_eq!(max_stack_height(&[(2, 2, 2), (2, 2, 2)]), 2);
    }

    #[test]
    fn rotation_lets_a_box_sit_on_another() {
        // (1, 2, 3) can sit on (4, 5, 6) with base 2 x 3 under base 4 x 5.
        assert_eq!(max_stack_height(&[(1, 2, 3), (4, 5, 6)]), 9);
    }

    #[test]
    fn known_answers() {
        assert_eq!(
            max_stack_height(&[(50, 45, 20), (95, 37, 53), (45, 23, 12)]),
            190
        );
        // The six boxes are rotations of one cuboid. Strictly larger bases allow only two
        // of them to stack: base 11 x 17 with height 7, then base 7 x 11 with height 17.
        assert_eq!(
            max_stack_height(&[
                (7, 11, 17),
                (7, 17, 11),
                (11, 7, 17),
                (11, 17, 7),
                (17, 7, 11),
                (17, 11, 7),
            ]),
            24
        );
    }

    #[test]
    fn boxes_with_a_zero_side_are_ignored() {
        assert_eq!(max_stack_height(&[(0, 5, 5), (2, 2, 2)]), 2);
        assert_eq!(max_stack_height(&[(0, 0, 0)]), 0);
    }
}
