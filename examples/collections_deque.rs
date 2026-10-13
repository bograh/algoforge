use algoforge::collections::deque::Deque;

fn is_palindrome(text: &str) -> bool {
    let mut letters = Deque::new();
    for c in text.chars().filter(|c| c.is_alphanumeric()) {
        letters.push_back(c.to_ascii_lowercase());
    }
    while letters.len() > 1 {
        if letters.pop_front() != letters.pop_back() {
            return false;
        }
    }
    true
}

fn main() {
    let mut queue = Deque::new();
    for job in ["build", "test", "lint"] {
        queue.push_back(job);
    }
    queue.push_front("hotfix");
    while let Some(job) = queue.pop_front() {
        println!("running {job}");
    }

    for phrase in ["A man, a plan, a canal: Panama", "deque"] {
        println!("{phrase:?} is a palindrome: {}", is_palindrome(phrase));
    }
}
