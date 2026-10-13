use algoforge::dp::partition_equal_subset::can_partition;

fn main() {
    let cases: [(&str, &[usize]); 4] = [
        ("[1, 5, 11, 5]", &[1, 5, 11, 5]),
        ("[1, 2, 3, 5]", &[1, 2, 3, 5]),
        ("[3, 3, 3, 3]", &[3, 3, 3, 3]),
        ("[100, 3, 3]", &[100, 3, 3]),
    ];
    for (label, nums) in cases {
        let verdict = if can_partition(nums) { "yes" } else { "no" };
        println!("{label:<14} can be split into equal halves: {verdict}");
    }
}
