//! Classical fourth-order Runge-Kutta method for ordinary differential equations.
//!
//! Solves an initial value problem `y' = f(t, y)`, `y(t0) = y0` with a fixed step
//! size. Each step samples the slope `f` four times: at the start, twice at the
//! midpoint (using two different estimates of `y` there), and at the end. A
//! weighted average of those slopes, `(k1 + 2 k2 + 2 k3 + k4) / 6`, advances the
//! solution. The local error is O(h^5), so the global error over a fixed interval
//! is O(h^4). The method is exact for right-hand sides that depend only on `t` and
//! are polynomials of degree up to three.
//!
//! [`rk4_solve`] returns the whole trajectory, and [`rk4_solve_final`] keeps only
//! the endpoint. Both return `None` when the solution blows up.
//!
//! - Time: O(steps) evaluations of `f`, four per step
//! - Space: O(steps) for [`rk4_solve`], O(1) for [`rk4_solve_final`]

/// Advances the solution of `y' = f(t, y)` by one step of size `h` from `(t, y)`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::runge_kutta::rk4_step;
///
/// // One step of y' = y from y = 1 with h = 0.1 is close to e^0.1.
/// let next = rk4_step(|_, y| y, 0.0, 1.0, 0.1);
/// assert!((next - 0.1f64.exp()).abs() < 1e-7);
/// ```
pub fn rk4_step<F>(mut f: F, t: f64, y: f64, h: f64) -> f64
where
    F: FnMut(f64, f64) -> f64,
{
    let k1 = f(t, y);
    let k2 = f(t + h / 2.0, y + h * k1 / 2.0);
    let k3 = f(t + h / 2.0, y + h * k2 / 2.0);
    let k4 = f(t + h, y + h * k3);
    y + h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4)
}

/// Solves `y' = f(t, y)` from `y(t0) = y0` to `t_end` in `steps` equal steps and
/// returns the `(t, y)` pairs, including the initial point.
///
/// Returns `None` if `steps` is zero or the solution stops being finite, which
/// happens when the integration runs into a singularity.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::runge_kutta::rk4_solve;
///
/// let path = rk4_solve(|_, y| y, 0.0, 1.0, 1.0, 100).unwrap();
/// let (t, y) = *path.last().unwrap();
/// assert!((t - 1.0).abs() < 1e-12);
/// assert!((y - 1f64.exp()).abs() < 1e-8);
/// ```
pub fn rk4_solve<F>(mut f: F, t0: f64, y0: f64, t_end: f64, steps: usize) -> Option<Vec<(f64, f64)>>
where
    F: FnMut(f64, f64) -> f64,
{
    if steps == 0 {
        return None;
    }
    let h = (t_end - t0) / steps as f64;
    let mut out = Vec::with_capacity(steps + 1);
    let mut y = y0;
    out.push((t0, y));
    for i in 0..steps {
        let t = t0 + h * i as f64;
        y = rk4_step(&mut f, t, y, h);
        if !y.is_finite() {
            return None;
        }
        out.push((t0 + h * (i + 1) as f64, y));
    }
    Some(out)
}

/// Solves `y' = f(t, y)` like [`rk4_solve`] but returns only the final `(t, y)`,
/// using constant memory regardless of the number of steps.
///
/// Returns `None` if `steps` is zero or the solution stops being finite.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::runge_kutta::rk4_solve_final;
///
/// // y' = 2t with y(0) = 0 is y = t^2, which RK4 reproduces exactly.
/// let (t, y) = rk4_solve_final(|t, _| 2.0 * t, 0.0, 0.0, 2.0, 3).unwrap();
/// assert_eq!(t, 2.0);
/// assert!((y - 4.0).abs() < 1e-12);
/// ```
pub fn rk4_solve_final<F>(
    mut f: F,
    t0: f64,
    y0: f64,
    t_end: f64,
    steps: usize,
) -> Option<(f64, f64)>
where
    F: FnMut(f64, f64) -> f64,
{
    if steps == 0 {
        return None;
    }
    let h = (t_end - t0) / steps as f64;
    let mut y = y0;
    for i in 0..steps {
        let t = t0 + h * i as f64;
        y = rk4_step(&mut f, t, y, h);
        if !y.is_finite() {
            return None;
        }
    }
    Some((t_end, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_steps_gives_none() {
        assert!(rk4_solve(|_, y| y, 0.0, 1.0, 1.0, 0).is_none());
        assert!(rk4_solve_final(|_, y| y, 0.0, 1.0, 1.0, 0).is_none());
    }

    #[test]
    fn exponential_growth_is_accurate() {
        // y' = y with y(0) = 1 has solution e^t, so y(1) = e.
        let path = rk4_solve(|_, y| y, 0.0, 1.0, 1.0, 100).unwrap();
        let (t, y) = *path.last().unwrap();
        assert!((t - 1.0).abs() < 1e-12);
        assert!((y - 1f64.exp()).abs() < 1e-8);
    }

    #[test]
    fn exact_for_polynomial_right_hand_side() {
        // y' = 2t with y(0) = 0 gives y = t^2; RK4 is exact for this case.
        let path = rk4_solve(|t, _| 2.0 * t, 0.0, 0.0, 2.0, 3).unwrap();
        let (_, y) = *path.last().unwrap();
        assert!((y - 4.0).abs() < 1e-12);
    }

    #[test]
    fn path_includes_initial_point_and_all_steps() {
        let path = rk4_solve(|_, _| 0.0, 0.0, 5.0, 1.0, 4).unwrap();
        assert_eq!(path.len(), 5);
        assert_eq!(path[0], (0.0, 5.0));
        assert!((path[4].0 - 1.0).abs() < 1e-12);
        assert!(path.iter().all(|&(_, y)| y == 5.0));
    }

    #[test]
    fn single_step_matches_rk4_step() {
        let direct = rk4_step(|t, y| t - y, 0.0, 1.0, 0.5);
        let path = rk4_solve(|t, y| t - y, 0.0, 1.0, 0.5, 1).unwrap();
        assert!((path[1].1 - direct).abs() < 1e-15);
    }

    #[test]
    fn halving_the_step_reduces_error() {
        let exact = 1f64.exp();
        let coarse = rk4_solve(|_, y| y, 0.0, 1.0, 1.0, 10).unwrap();
        let fine = rk4_solve(|_, y| y, 0.0, 1.0, 1.0, 20).unwrap();
        let coarse_err = (coarse.last().unwrap().1 - exact).abs();
        let fine_err = (fine.last().unwrap().1 - exact).abs();
        assert!(fine_err < coarse_err / 10.0);
    }

    #[test]
    fn final_value_matches_full_path() {
        let full = rk4_solve(|_, y| y, 0.0, 1.0, 1.0, 50).unwrap();
        let (t, y) = rk4_solve_final(|_, y| y, 0.0, 1.0, 1.0, 50).unwrap();
        assert_eq!((t, y), *full.last().unwrap());
    }

    #[test]
    fn singularity_gives_none() {
        // y' = 1 / (t - 1) blows up at t = 1, which is a node for h = 0.5.
        assert!(rk4_solve(|t, _| 1.0 / (t - 1.0), 0.0, 0.0, 2.0, 4).is_none());
    }
}
