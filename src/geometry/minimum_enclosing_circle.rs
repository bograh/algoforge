//! Minimum enclosing circle (Welzl's algorithm).

/// A circle described by its center and radius.
#[derive(Debug, Clone, Copy)]
pub struct Circle {
    /// Center of the circle.
    pub center: (f64, f64),
    /// Radius of the circle.
    pub radius: f64,
}

const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const EPS: f64 = 1e-9;

/// Returns the smallest circle that contains every point.
///
/// The input is shuffled with a fixed-seed generator, so the result is
/// deterministic. Returns `None` for an empty input.
pub fn minimum_enclosing_circle(points: &[(f64, f64)]) -> Option<Circle> {
    if points.is_empty() {
        return None;
    }
    let mut pts = points.to_vec();
    shuffle(&mut pts, SEED);

    let mut circle = Circle {
        center: pts[0],
        radius: 0.0,
    };
    for (i, &pi) in pts.iter().enumerate().skip(1) {
        if contains(&circle, pi) {
            continue;
        }
        circle = Circle {
            center: pi,
            radius: 0.0,
        };
        for (j, &pj) in pts[..i].iter().enumerate() {
            if contains(&circle, pj) {
                continue;
            }
            circle = from_two(pi, pj);
            for &pk in &pts[..j] {
                if !contains(&circle, pk) {
                    circle = from_three(pi, pj, pk);
                }
            }
        }
    }
    Some(circle)
}

/// Fisher-Yates shuffle driven by a small linear congruential generator.
fn shuffle(items: &mut [(f64, f64)], seed: u64) {
    let mut state = seed;
    for i in (1..items.len()).rev() {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let j = ((state >> 33) % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
}

fn contains(circle: &Circle, p: (f64, f64)) -> bool {
    let dist = (p.0 - circle.center.0).hypot(p.1 - circle.center.1);
    dist <= circle.radius + EPS * circle.radius.max(1.0)
}

/// Smallest circle with `a` and `b` on its boundary.
fn from_two(a: (f64, f64), b: (f64, f64)) -> Circle {
    Circle {
        center: ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
        radius: (a.0 - b.0).hypot(a.1 - b.1) / 2.0,
    }
}

/// Circle through three points. Collinear triples fall back to the widest pair.
fn from_three(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> Circle {
    let (ax, ay) = (a.0 - c.0, a.1 - c.1);
    let (bx, by) = (b.0 - c.0, b.1 - c.1);
    let d = 2.0 * (ax * by - ay * bx);
    let scale = ax * ax + ay * ay + bx * bx + by * by;
    if d.abs() <= 1e-12 * scale {
        let mut best = from_two(a, b);
        for other in [from_two(a, c), from_two(b, c)] {
            if other.radius > best.radius {
                best = other;
            }
        }
        return best;
    }
    let a2 = ax * ax + ay * ay;
    let b2 = bx * bx + by * by;
    let ux = (by * a2 - ay * b2) / d;
    let uy = (ax * b2 - bx * a2) / d;
    Circle {
        center: (c.0 + ux, c.1 + uy),
        radius: ux.hypot(uy),
    }
}
