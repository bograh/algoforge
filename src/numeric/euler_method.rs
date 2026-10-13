//! Forward Euler method for ordinary differential equations.

/// Advances the solution of `y' = f(t, y)` by one Euler step of size `h`.
pub fn euler_step<F>(_f: F, _t: f64, _y: f64, _h: f64) -> f64
where
    F: FnMut(f64, f64) -> f64,
{
    todo!()
}

/// Solves `y' = f(t, y)` from `y(t0) = y0` to `t_end` in `steps` equal steps and
/// returns the `(t, y)` pairs, including the initial point.
///
/// Returns `None` if `steps` is zero.
pub fn euler_solve<F>(
    _f: F,
    _t0: f64,
    _y0: f64,
    _t_end: f64,
    _steps: usize,
) -> Option<Vec<(f64, f64)>>
where
    F: FnMut(f64, f64) -> f64,
{
    todo!()
}
