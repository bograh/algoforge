use algoforge::searching::find_peak_element::{find_all_peaks, find_peak};

fn main() {
    let signal = [1, 4, 9, 6, 2, 3, 8, 5];
    if let Some(i) = find_peak(&signal) {
        println!("one peak at index {i} with value {}", signal[i]);
    }
    println!("all peaks: {:?}", find_all_peaks(&signal));
}
