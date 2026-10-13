use algoforge::searching::golden_section_search::golden_section_search;

fn main() {
    // Cost of running a batch at a given temperature: a bowl with its minimum near 62.5.
    let cost = |t: f64| (t - 62.5).powi(2) / 10.0 + 4.0;
    let best = golden_section_search(cost, 20.0, 100.0, 1e-6);
    println!("best temperature: {best:.4}");
    println!("cost there: {:.4}", cost(best));
}
