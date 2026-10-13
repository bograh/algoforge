use std::collections::HashMap;

use algoforge::collections::count_min_sketch::CountMinSketch;

fn main() {
    let text = "to be or not to be that is the question to be";
    let mut sketch = CountMinSketch::new(64, 4).unwrap();
    let mut exact: HashMap<&str, u64> = HashMap::new();
    for word in text.split_whitespace() {
        sketch.add(word, 1);
        *exact.entry(word).or_insert(0) += 1;
    }

    println!("words counted: {}", sketch.total());
    for word in ["to", "be", "question", "banana"] {
        let truth = exact.get(word).copied().unwrap_or(0);
        println!(
            "{word:>9}: exact {truth:>2}, estimate {:>2}",
            sketch.estimate(word)
        );
    }
}
