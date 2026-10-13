use algoforge::dp::weighted_job_scheduling::max_weight_schedule;

fn main() {
    let jobs = [(1, 4, 3), (3, 6, 4), (5, 8, 2), (0, 2, 9), (7, 9, 1)];
    let (total, chosen) = max_weight_schedule(&jobs);
    println!("jobs (start, end, weight): {jobs:?}");
    println!("best total weight: {total}");
    for i in chosen {
        let (start, end, weight) = jobs[i];
        println!("  job {i}: [{start}, {end}) worth {weight}");
    }
}
