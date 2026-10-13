use algoforge::math::chinese_remainder::chinese_remainder;

fn main() {
    // Sun Zi's problem: a number that leaves remainders 2, 3, 2 when divided by 3, 5, 7.
    let system = [(2, 3), (3, 5), (2, 7)];
    match chinese_remainder(&system) {
        Some((x, m)) => println!("x = {x} (mod {m})"),
        None => println!("inconsistent system"),
    }

    // Shared factor 2 with consistent residues, then an inconsistent variant.
    println!("{:?}", chinese_remainder(&[(2, 4), (4, 6)]));
    println!("{:?}", chinese_remainder(&[(1, 4), (2, 6)]));
}
