//! Box stacking.

/// Returns the greatest total height of a stack of boxes that may be rotated freely.
///
/// Each box is given as its three side lengths. A box may only sit on another box whose
/// base is larger in both dimensions.
pub fn max_stack_height(boxes: &[(u64, u64, u64)]) -> u64 {
    // Each box has three orientations, stored as (base short side, base long side, height,
    // box index) so that a box is never stacked on one of its own orientations.
    let mut orientations: Vec<(u64, u64, u64, usize)> = boxes
        .iter()
        .enumerate()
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
