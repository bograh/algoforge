use algoforge::collections::open_addressing_map::OpenAddressingMap;

fn main() {
    let text = "the quick brown fox jumps over the lazy dog the end";
    let mut counts = OpenAddressingMap::new();
    for word in text.split_whitespace() {
        let next = counts.get(&word).copied().unwrap_or(0) + 1;
        counts.insert(word, next);
    }
    println!("distinct words: {}", counts.len());
    println!("'the' appears {:?} times", counts.get(&"the"));

    counts.remove(&"the");
    println!("after removing 'the': {} words", counts.len());

    let mut top: Vec<(&&str, &i32)> = counts.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (word, count) in top.iter().take(3) {
        println!("{word}: {count}");
    }
}
