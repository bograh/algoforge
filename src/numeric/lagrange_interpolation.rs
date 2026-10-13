//! Lagrange polynomial interpolation.
//!
//! Given `n` points with distinct abscissae, there is exactly one polynomial of
//! degree below `n` through all of them. The Lagrange form writes it as a sum of
//! basis polynomials, each equal to one at its own node and zero at the others.
//!
//! Evaluating the basis form directly costs O(n^2) per point. The barycentric
//! form rewrites the same polynomial using weights `w_i = 1 / prod_{j != i}(x_i -
//! x_j)`, which depend only on the nodes. Once those weights are computed in
//! O(n^2), every evaluation costs O(n) and avoids the extra cancellation of the
//! naive product. [`Lagrange`] stores the weights so repeated evaluations are cheap.
//!
//! Interpolation at equally spaced nodes can oscillate badly near the ends of the
//! interval (Runge's phenomenon), so prefer well-spaced nodes or fewer points.
//!
//! - Setup: O(n^2) time for the weights, O(n) space
//! - Evaluation: O(n) per point with [`Lagrange::eval`]

/// Evaluates at `x` the unique polynomial of degree below `xs.len()` that passes
/// through the points `(xs[i], ys[i])`.
///
/// Returns `None` if the slices are empty, differ in length, or contain a
/// repeated node (the interpolant is then not unique). For many evaluations on
/// the same nodes, build a [`Lagrange`] once and reuse it.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::lagrange_interpolation::lagrange_interpolate;
///
/// // Three samples of y = x^2 recover the parabola exactly.
/// let v = lagrange_interpolate(&[0.0, 1.0, 2.0], &[0.0, 1.0, 4.0], 1.5).unwrap();
/// assert!((v - 2.25).abs() < 1e-12);
/// assert_eq!(lagrange_interpolate(&[1.0, 1.0], &[2.0, 3.0], 0.0), None);
/// ```
pub fn lagrange_interpolate(xs: &[f64], ys: &[f64], x: f64) -> Option<f64> {
    Lagrange::new(xs, ys).map(|poly| poly.eval(x))
}

/// A precomputed Lagrange interpolant that can be evaluated many times cheaply.
///
/// Uses the barycentric form: the weights `w_i = 1 / prod_{j != i} (x_i - x_j)`
/// are computed once in O(n^2), and each evaluation then costs O(n).
///
/// # Examples
///
/// ```
/// use algoforge::numeric::lagrange_interpolation::Lagrange;
///
/// let line = Lagrange::new(&[0.0, 1.0], &[1.0, 3.0]).unwrap();
/// assert!((line.eval(4.0) - 9.0).abs() < 1e-12);
/// assert_eq!(line.eval(1.0), 3.0);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Lagrange {
    xs: Vec<f64>,
    ys: Vec<f64>,
    weights: Vec<f64>,
}

impl Lagrange {
    /// Builds the interpolant through `(xs[i], ys[i])`. Returns `None` if the
    /// slices are empty, differ in length, or contain a repeated node.
    pub fn new(xs: &[f64], ys: &[f64]) -> Option<Self> {
        if xs.is_empty() || xs.len() != ys.len() {
            return None;
        }
        let mut weights = Vec::with_capacity(xs.len());
        for (i, &xi) in xs.iter().enumerate() {
            let mut w = 1.0;
            for (j, &xj) in xs.iter().enumerate() {
                if i != j {
                    if xi == xj {
                        return None;
                    }
                    w /= xi - xj;
                }
            }
            weights.push(w);
        }
        Some(Self {
            xs: xs.to_vec(),
            ys: ys.to_vec(),
            weights,
        })
    }

    /// Evaluates the interpolant at `x`.
    pub fn eval(&self, x: f64) -> f64 {
        let mut numerator = 0.0;
        let mut denominator = 0.0;
        for ((&xi, &yi), &wi) in self.xs.iter().zip(&self.ys).zip(&self.weights) {
            if x == xi {
                return yi;
            }
            let t = wi / (x - xi);
            numerator += t * yi;
            denominator += t;
        }
        numerator / denominator
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_mismatched_input_gives_none() {
        assert_eq!(lagrange_interpolate(&[], &[], 0.0), None);
        assert_eq!(lagrange_interpolate(&[0.0, 1.0], &[1.0], 0.0), None);
    }

    #[test]
    fn single_point_is_constant() {
        assert_eq!(lagrange_interpolate(&[2.0], &[7.0], 100.0), Some(7.0));
    }

    #[test]
    fn reproduces_the_data_points() {
        let xs = [0.0, 1.0, 3.0];
        let ys = [2.0, -1.0, 5.0];
        for (&x, &y) in xs.iter().zip(&ys) {
            let v = lagrange_interpolate(&xs, &ys, x).unwrap();
            assert!((v - y).abs() < 1e-12);
        }
    }

    #[test]
    fn recovers_a_quadratic_between_nodes() {
        // Three samples of y = x^2 determine that parabola exactly.
        let xs = [0.0, 1.0, 2.0];
        let ys = [0.0, 1.0, 4.0];
        let v = lagrange_interpolate(&xs, &ys, 1.5).unwrap();
        assert!((v - 2.25).abs() < 1e-12);
    }

    #[test]
    fn extrapolates_linear_data() {
        let v = lagrange_interpolate(&[0.0, 1.0], &[1.0, 3.0], 4.0).unwrap();
        assert!((v - 9.0).abs() < 1e-12);
    }

    #[test]
    fn order_of_points_does_not_matter() {
        let a = lagrange_interpolate(&[0.0, 1.0, 2.0], &[1.0, 0.0, 5.0], 0.5).unwrap();
        let b = lagrange_interpolate(&[2.0, 0.0, 1.0], &[5.0, 1.0, 0.0], 0.5).unwrap();
        assert!((a - b).abs() < 1e-12);
    }

    #[test]
    fn repeated_node_gives_none() {
        assert_eq!(lagrange_interpolate(&[1.0, 1.0], &[2.0, 3.0], 0.0), None);
        assert_eq!(Lagrange::new(&[0.0, 2.0, 0.0], &[1.0, 1.0, 1.0]), None);
    }

    #[test]
    fn precomputed_matches_one_shot() {
        let xs = [0.0, 1.0, 2.5, 4.0];
        let ys = [1.0, -2.0, 0.5, 3.0];
        let poly = Lagrange::new(&xs, &ys).unwrap();
        for x in [-1.0, 0.3, 1.7, 3.9] {
            let one_shot = lagrange_interpolate(&xs, &ys, x).unwrap();
            assert!((poly.eval(x) - one_shot).abs() < 1e-10);
        }
    }

    #[test]
    fn evaluating_at_a_node_returns_exact_value() {
        let poly = Lagrange::new(&[0.0, 1.0], &[4.0, 9.0]).unwrap();
        assert_eq!(poly.eval(1.0), 9.0);
    }
}
