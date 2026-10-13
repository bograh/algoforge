use algoforge::math::next_permutation::next_permutation;

fn main() {
    let mut letters = ['a', 'b', 'c'];
    loop {
        println!("{}", letters.iter().collect::<String>());
        if !next_permutation(&mut letters) {
            break;
        }
    }

    // Repeated letters: each distinct arrangement appears once.
    let mut digits = [1, 1, 2];
    let mut count = 1;
    while next_permutation(&mut digits) {
        count += 1;
    }
    println!("distinct arrangements of [1, 1, 2]: {count}");
}
