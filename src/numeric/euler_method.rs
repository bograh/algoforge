//! Forward Euler method for ordinary differential equations.
//!
//! Forward Euler is the simplest way to march `y' = f(t, y)` forward: take the slope
//! at the current point and move along it for one step, `y_{n+1} = y_n + h f(t_n,
//! y_n)`. It needs one slope evaluation per step and is first-order accurate, so the
//! global error scales with `h`. Halving the step roughly halves the error, which
//! makes it a useful baseline but a slow one for demanding problems.
//!
//! [`heun_step`] adds a second slope evaluation at the predicted endpoint and
//! averages the two. That raises the order to two, so the error scales with `h^2`.
//!
//! Both solvers return `None` when the solution stops being finite.
//!
//! - Time: O(steps) evaluations of `f` for Euler, twice that for Heun
//! - Space: O(steps) for the returned path

/// Advances the solution of `y' = f(t, y)` by one Euler step of size `h`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::euler_method::euler_step;
///
/// // y' = 3 at y = 2 gives 2 + 0.5 * 3.
/// assert_eq!(euler_step(|_, _| 3.0, 0.0, 2.0, 0.5), 3.5);
/// ```
pub fn euler_step<F>(mut f: F, t: f64, y: f64, h: f64) -> f64
where
    F: FnMut(f64, f64) -> f64,
{
    y + h * f(t, y)
}

/// Solves `y' = f(t, y)` from `y(t0) = y0` to `t_end` in `steps` equal steps and
/// returns the `(t, y)` pairs, including the initial point.
///
/// Returns `None` if `steps` is zero or the solution stops being finite.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::euler_method::euler_solve;
///
/// // y' = 2 with y(0) = 1 is y = 1 + 2t, reproduced exactly by Euler.
/// let path = euler_solve(|_, _| 2.0, 0.0, 1.0, 3.0, 6).unwrap();
/// assert!((path.last().unwrap().1 - 7.0).abs() < 1e-12);
/// ```
pub fn euler_solve<F>(
    mut f: F,
    t0: f64,
    y0: f64,
    t_end: f64,
    steps: usize,
) -> Option<Vec<(f64, f64)>>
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
        y = euler_step(&mut f, t, y, h);
        if !y.is_finite() {
            return None;
        }
        out.push((t0 + h * (i + 1) as f64, y));
    }
    Some(out)
}

/// Advances the solution by one Heun (improved Euler) step.
///
/// Heun averages the slope at the start and the slope at the Euler predictor,
/// which makes the method second-order accurate.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::euler_method::heun_step;
///
/// // Heun is exact for y' = 2 from any point.
/// assert_eq!(heun_step(|_, _| 2.0, 0.0, 1.0, 0.5), 2.0);
/// ```
pub fn heun_step<F>(mut f: F, t: f64, y: f64, h: f64) -> f64
where
    F: FnMut(f64, f64) -> f64,
{
    let k1 = f(t, y);
    let k2 = f(t + h, y + h * k1);
    y + h / 2.0 * (k1 + k2)
}

/// Solves `y' = f(t, y)` like [`euler_solve`] but with Heun steps, returning the
/// `(t, y)` pairs. Returns `None` if `steps` is zero or the solution stops being
/// finite.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::euler_method::heun_solve;
///
/// let path = heun_solve(|_, y| y, 0.0, 1.0, 1.0, 100).unwrap();
/// assert!((path.last().unwrap().1 - 1f64.exp()).abs() < 1e-4);
/// ```
pub fn heun_solve<F>(
    mut f: F,
    t0: f64,
    y0: f64,
    t_end: f64,
    steps: usize,
) -> Option<Vec<(f64, f64)>>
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
        y = heun_step(&mut f, t, y, h);
        if !y.is_finite() {
            return None;
        }
        out.push((t0 + h * (i + 1) as f64, y));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_steps_gives_none() {
        assert!(euler_solve(|_, y| y, 0.0, 1.0, 1.0, 0).is_none());
        assert!(heun_solve(|_, y| y, 0.0, 1.0, 1.0, 0).is_none());
    }

    #[test]
    fn single_step_follows_the_slope() {
        // y' = 3 at y = 2 gives y1 = 2 + 0.5 * 3.
        assert_eq!(euler_step(|_, _| 3.0, 0.0, 2.0, 0.5), 3.5);
    }

    #[test]
    fn linear_growth_is_exact() {
        // y' = 2 with y(0) = 1 is y = 1 + 2t, which Euler reproduces exactly.
        let path = euler_solve(|_, _| 2.0, 0.0, 1.0, 3.0, 6).unwrap();
        assert!((path.last().unwrap().1 - 7.0).abs() < 1e-12);
    }

    #[test]
    fn exponential_growth_converges_slowly() {
        // y' = y with y(0) = 1: with 1000 steps the error is about 1.4e-3.
        let path = euler_solve(|_, y| y, 0.0, 1.0, 1.0, 1000).unwrap();
        let err = (path.last().unwrap().1 - 1f64.exp()).abs();
        assert!(err < 2e-3);
    }

    #[test]
    fn path_includes_initial_point() {
        let path = euler_solve(|_, _| 0.0, 0.5, 4.0, 1.5, 2).unwrap();
        assert_eq!(path.len(), 3);
        assert_eq!(path[0], (0.5, 4.0));
        assert!((path[2].0 - 1.5).abs() < 1e-12);
    }

    #[test]
    fn halving_the_step_halves_the_error() {
        let exact = 1f64.exp();
        let coarse = euler_solve(|_, y| y, 0.0, 1.0, 1.0, 100).unwrap();
        let fine = euler_solve(|_, y| y, 0.0, 1.0, 1.0, 200).unwrap();
        let coarse_err = (coarse.last().unwrap().1 - exact).abs();
        let fine_err = (fine.last().unwrap().1 - exact).abs();
        let ratio = coarse_err / fine_err;
        assert!(ratio > 1.8 && ratio < 2.2);
    }

    #[test]
    fn heun_is_exact_for_linear_growth() {
        let path = heun_solve(|_, _| 2.0, 0.0, 1.0, 3.0, 2).unwrap();
        assert!((path.last().unwrap().1 - 7.0).abs() < 1e-12);
    }

    #[test]
    fn heun_beats_euler_on_exponential() {
        let exact = 1f64.exp();
        let euler = euler_solve(|_, y| y, 0.0, 1.0, 1.0, 100).unwrap();
        let heun = heun_solve(|_, y| y, 0.0, 1.0, 1.0, 100).unwrap();
        let euler_err = (euler.last().unwrap().1 - exact).abs();
        let heun_err = (heun.last().unwrap().1 - exact).abs();
        assert!(heun_err < euler_err / 100.0);
    }

    #[test]
    fn blow_up_gives_none() {
        // y' = y^2 from y(0) = 1 blows up at t = 1; integrating to t = 2 fails.
        assert!(euler_solve(|_, y| y * y, 0.0, 1.0, 2.0, 1000).is_none());
    }
}
