//! Forward Euler method for ordinary differential equations.

/// Advances the solution of `y' = f(t, y)` by one Euler step of size `h`.
pub fn euler_step<F>(mut f: F, t: f64, y: f64, h: f64) -> f64
where
    F: FnMut(f64, f64) -> f64,
{
    y + h * f(t, y)
}

/// Solves `y' = f(t, y)` from `y(t0) = y0` to `t_end` in `steps` equal steps and
/// returns the `(t, y)` pairs, including the initial point.
///
/// Returns `None` if `steps` is zero.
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
}
