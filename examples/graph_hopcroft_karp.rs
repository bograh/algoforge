use algoforge::graph::hopcroft_karp::{hopcroft_karp, matching_size};

fn main() {
    // Each student lists the courses they can take; each course has one seat.
    let students: Vec<Vec<usize>> = vec![vec![0, 1], vec![0], vec![1, 2], vec![2]];
    let m = hopcroft_karp(&students, 3);
    println!("seated students: {}", matching_size(&m));
    for (s, course) in m.iter().enumerate() {
        println!("student {s} -> {course:?}");
    }
}
