use algoforge::strings::reverse_words::{reverse_each_word, reverse_words};

fn main() {
    let sentence = "  the sky   is blue ";
    println!("reversed words:      {:?}", reverse_words(sentence));
    println!(
        "reversed characters: {:?}",
        reverse_each_word("hello  brave world")
    );
}
