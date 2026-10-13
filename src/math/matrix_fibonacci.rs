//! Fibonacci numbers by matrix exponentiation.

type Matrix = [[u64; 2]; 2];

fn mat_mul(a: Matrix, b: Matrix) -> Matrix {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

/// Returns the `n`-th Fibonacci number, with `F(0) = 0` and `F(1) = 1`.
///
/// Uses `[[1, 1], [1, 0]]^n = [[F(n+1), F(n)], [F(n), F(n-1)]]`. Results up to
/// `F(92)` are computed without overflow.
pub fn fibonacci(n: u64) -> u64 {
    let mut result: Matrix = [[1, 0], [0, 1]];
    let mut base: Matrix = [[1, 1], [1, 0]];
    let mut e = n;
    while e > 0 {
        if e & 1 == 1 {
            result = mat_mul(result, base);
        }
        e >>= 1;
        if e > 0 {
            base = mat_mul(base, base);
        }
    }
    result[0][1]
}
