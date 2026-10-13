use algoforge::searching::lower_bound::lower_bound;

fn main() {
    let timestamps = [100, 250, 250, 400, 900];
    for t in [50, 250, 300, 1000] {
        let pos = lower_bound(&timestamps, &t);
        println!("insert {t} at position {pos}");
    }
}
