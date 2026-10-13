use algoforge::numeric::pearson_correlation::{correlation, spearman};

fn main() {
    let hours_studied = [2.0, 4.0, 5.0, 7.0, 9.0, 10.0];
    let exam_score = [52.0, 60.0, 58.0, 71.0, 85.0, 90.0];
    let r = correlation(&hours_studied, &exam_score).expect("valid series");
    println!("pearson r:  {r:.4}");
    let rho = spearman(&hours_studied, &exam_score).expect("valid series");
    println!("spearman rho: {rho:.4}");
    println!(
        "constant series: {:?}",
        correlation(&[1.0, 1.0, 1.0], &exam_score[..3])
    );
}
