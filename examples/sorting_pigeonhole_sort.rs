use algoforge::sorting::pigeonhole_sort::pigeonhole_sort;

fn main() {
    let mut grades: Vec<u8> = vec![48, 42, 41, 42, 47, 40, 50];
    pigeonhole_sort(&mut grades).expect("grades fit in a small key range");
    println!("sorted grades: {grades:?}");

    let mut temps: Vec<i16> = vec![-5, 12, -5, 3, 0];
    pigeonhole_sort(&mut temps).expect("temperatures fit in a small key range");
    println!("sorted temperatures: {temps:?}");

    let mut wide = vec![i64::MIN, 0, i64::MAX];
    match pigeonhole_sort(&mut wide) {
        Ok(()) => println!("wide input sorted: {wide:?}"),
        Err(e) => println!("wide input rejected: {e}"),
    }
}
