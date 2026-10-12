use algoforge::searching::quickselect::quickselect;

fn main() {
    let mut latencies_ms = vec![120, 45, 300, 80, 95, 60, 210];
    let mid = latencies_ms.len() / 2;
    let median = quickselect(&mut latencies_ms, mid).copied();
    println!("median latency: {median:?} ms");

    let mut scores = vec![10, 10, 10];
    println!("rank 9 of 3 values: {:?}", quickselect(&mut scores, 9));
}
