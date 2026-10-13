use algoforge::math::permutations::permutations;

fn main() {
    let letters = ['a', 'b', 'c'];
    for perm in permutations(&letters) {
        let s: String = perm.iter().collect();
        println!("{s}");
    }
    println!("total: {}", permutations(&[1, 2, 3, 4]).len());
}
