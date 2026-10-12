use algoforge::math::extended_gcd::{extended_gcd, solve_linear_diophantine};

fn main() {
    let (a, b) = (240, 46);
    let (g, x, y) = extended_gcd(a, b);
    println!("gcd({a}, {b}) = {g} = {a} * {x} + {b} * {y}");

    let (a, b, c) = (6, 9, 12);
    match solve_linear_diophantine(a, b, c) {
        Some((x, y)) => println!("{a}x + {b}y = {c} has solution x = {x}, y = {y}"),
        None => println!("{a}x + {b}y = {c} has no integer solution"),
    }

    let (a, b, c) = (6, 9, 4);
    println!("{a}x + {b}y = {c}: {:?}", solve_linear_diophantine(a, b, c));
}
