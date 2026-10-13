use algoforge::collections::stack::Stack;

/// Checks that every bracket in `text` is closed in the right order.
fn balanced(text: &str) -> bool {
    let mut open = Stack::new();
    for ch in text.chars() {
        match ch {
            '(' | '[' | '{' => open.push(ch),
            ')' | ']' | '}' => {
                let expected = match ch {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if open.pop() != Some(expected) {
                    return false;
                }
            }
            _ => {}
        }
    }
    open.is_empty()
}

fn main() {
    for text in ["(a[b]{c})", "(]", "((", "{[()()]}"] {
        println!("{text:>10} balanced: {}", balanced(text));
    }
    let stack: Stack<i32> = (1..=4).collect();
    let top_down: Vec<i32> = stack.iter().copied().collect();
    println!("top to bottom: {top_down:?}");
}
