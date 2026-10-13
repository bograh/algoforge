use algoforge::collections::persistent_stack::PersistentStack;

fn main() {
    // Two edits branch off the same base version, and the base stays intact.
    let base = PersistentStack::new().push("draft").push("saved");
    let edited = base.push("bold");
    let reverted = base.push("undo");

    println!("base:     {base:?}");
    println!("edited:   {edited:?}");
    println!("reverted: {reverted:?}");

    if let Some((top, rest)) = edited.pop() {
        println!("popped {top}, leaving {} values", rest.len());
    }
    println!("base still has {} values", base.len());
}
