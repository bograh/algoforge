use algoforge::strings::word_frequency::{count_words, top_words};

fn main() {
    let text = "The quick brown fox. The lazy dog, the end!";
    println!("distinct words: {}", count_words(text).len());
    for (word, count) in top_words(text, 3) {
        println!("{word:>6}: {count}");
    }
}
