use algoforge::numeric::matrix::Matrix;

fn main() {
    let a = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).expect("2x3 data");
    let b = Matrix::new(3, 2, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]).expect("3x2 data");

    let product = a.multiply(&b).expect("inner dimensions agree");
    println!("A * B = {product:?}");
    println!("A^T   = {:?}", a.transpose());

    let fib = Matrix::new(2, 2, vec![1.0, 1.0, 1.0, 0.0]).expect("2x2 data");
    for n in [5, 10, 20] {
        let f = fib.pow(n).and_then(|m| m.get(0, 1));
        println!("F({n}) from [[1,1],[1,0]]^{n}: {f:?}");
    }

    println!("A * A (shape mismatch): {:?}", a.multiply(&a));
}
