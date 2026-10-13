use algoforge::searching::median_of_medians::{lower_median, select_kth};

fn main() {
    let mut response_times = vec![230, 40, 115, 90, 310, 75, 150];
    let p2 = select_kth(&mut response_times, 1);
    println!("second fastest response: {p2:?} ms");

    let mut sample = vec![12, 99, 7, 45];
    println!("lower median: {:?}", lower_median(&mut sample));
}
