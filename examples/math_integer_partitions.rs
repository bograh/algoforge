use algoforge::math::integer_partitions::{count, partitions};

fn main() {
    for n in [5, 10, 20] {
        println!("p({n}) = {:?}", count(n));
    }

    let listed = partitions(5);
    println!("partitions of 5:");
    for parts in &listed {
        let text: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
        println!("  {}", text.join(" + "));
    }
}
