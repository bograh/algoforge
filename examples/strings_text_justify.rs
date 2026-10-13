use algoforge::strings::text_justify::{justify_text, text_justify};

fn main() {
    let words = [
        "This",
        "is",
        "an",
        "example",
        "of",
        "text",
        "justification.",
    ];
    println!("width 16:");
    for line in text_justify(&words, 16).expect("every word fits") {
        println!("|{line}|");
    }

    let paragraph = "Rust gives you control over memory without a garbage collector";
    println!("width 20 from a paragraph:");
    match justify_text(paragraph, 20) {
        Some(lines) => {
            for line in lines {
                println!("|{line}|");
            }
        }
        None => println!("a word is wider than the line"),
    }

    println!(
        "width 3 with \"enormous\": {:?}",
        text_justify(&["enormous"], 3)
    );
}
