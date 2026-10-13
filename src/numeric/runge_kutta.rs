//! Classical fourth-order Runge-Kutta method for ordinary differential equations.

/// Advances the solution of `y' = f(t, y)` by one step of size `h` from `(t, y)`.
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
/// Returns `None` if `steps` is zero.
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
        out.push((t0 + h * (i + 1) as f64, y));
    }
    Some(out)
}
