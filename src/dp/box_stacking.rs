//! Box stacking.

/// Returns the greatest total height of a stack of boxes that may be rotated freely.
///
/// Each box is given as its three side lengths. A box may only sit on another box whose
/// base is larger in both dimensions.
pub fn max_stack_height(boxes: &[(u64, u64, u64)]) -> u64 {
    // Each box has three orientations. Store them as (base short side, base long side, height).
    let mut orientations: Vec<(u64, u64, u64)> = boxes
        .iter()
        .flat_map(|&(x, y, z)| {
            [
                (x.min(y), x.max(y), z),
                (x.min(z), x.max(z), y),
                (y.min(z), y.max(z), x),
            ]
        })
        .collect();
    // A box can only rest on one with a strictly larger base, so sorting by base area
    // (largest first) puts every possible supporting box before the box it supports.
    orientations.sort_by_key(|&(a, b, _)| std::cmp::Reverse(a * b));

    // best[i] is the tallest stack whose top box is orientation i.
    let mut best: Vec<u64> = orientations.iter().map(|o| o.2).collect();
    for i in 0..orientations.len() {
        for j in 0..i {
            let (below, above) = (orientations[j], orientations[i]);
            if below.0 > above.0 && below.1 > above.1 {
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
}
