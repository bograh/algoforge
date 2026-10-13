use algoforge::math::collatz::collatz_steps;

fn main() {
    for n in [6u64, 27, 97] {
        println!("collatz_steps({n}) = {:?}", collatz_steps(n));
    }

    // Walk the trajectory of 6 explicitly.
    let mut n = 6u64;
    let mut path = vec![n];
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        path.push(n);
    }
    println!("trajectory of 6: {path:?}");
}
